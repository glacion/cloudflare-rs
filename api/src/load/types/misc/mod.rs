use crate::load::types::*;

    ///`LoadBalancersPatchLoadBalancerBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "adaptive_routing": {
    ///      "$ref": "#/components/schemas/load-balancing_adaptive_routing"
    ///    },
    ///    "country_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_country_pools"
    ///    },
    ///    "default_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_default_pools"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-enabled"
    ///    },
    ///    "fallback_pool": {
    ///      "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///    },
    ///    "location_strategy": {
    ///      "$ref": "#/components/schemas/load-balancing_location_strategy"
    ///    },
    ///    "name": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-name"
    ///    },
    ///    "pop_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///    },
    ///    "proxied": {
    ///      "$ref": "#/components/schemas/load-balancing_proxied"
    ///    },
    ///    "random_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_random_steering"
    ///    },
    ///    "region_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_region_pools"
    ///    },
    ///    "rules": {
    ///      "$ref": "#/components/schemas/load-balancing_rules"
    ///    },
    ///    "session_affinity": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity"
    ///    },
    ///    "session_affinity_attributes": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///    },
    ///    "session_affinity_ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity_ttl"
    ///    },
    ///    "steering_policy": {
    ///      "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///    },
    ///    "ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_ttl"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancersPatchLoadBalancerBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub adaptive_routing: ::std::option::Option<LoadBalancingAdaptiveRouting>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub country_pools: ::std::option::Option<LoadBalancingCountryPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_pools: ::std::option::Option<LoadBalancingDefaultPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingComponentsSchemasEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fallback_pool: ::std::option::Option<LoadBalancingFallbackPool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub location_strategy: ::std::option::Option<LoadBalancingLocationStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingComponentsSchemasName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pop_pools: ::std::option::Option<LoadBalancingPopPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<LoadBalancingProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub random_steering: ::std::option::Option<LoadBalancingRandomSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region_pools: ::std::option::Option<LoadBalancingRegionPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rules: ::std::option::Option<LoadBalancingRules>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity: ::std::option::Option<LoadBalancingSessionAffinity>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_attributes:
            ::std::option::Option<LoadBalancingSessionAffinityAttributes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_ttl: ::std::option::Option<LoadBalancingSessionAffinityTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub steering_policy: ::std::option::Option<LoadBalancingSteeringPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<LoadBalancingTtl>,
    }

    impl ::std::default::Default for LoadBalancersPatchLoadBalancerBody {
        fn default() -> Self {
            Self {
                adaptive_routing: Default::default(),
                country_pools: Default::default(),
                default_pools: Default::default(),
                description: Default::default(),
                enabled: Default::default(),
                fallback_pool: Default::default(),
                location_strategy: Default::default(),
                name: Default::default(),
                pop_pools: Default::default(),
                proxied: Default::default(),
                random_steering: Default::default(),
                region_pools: Default::default(),
                rules: Default::default(),
                session_affinity: Default::default(),
                session_affinity_attributes: Default::default(),
                session_affinity_ttl: Default::default(),
                steering_policy: Default::default(),
                ttl: Default::default(),
            }
        }
    }

    impl LoadBalancersPatchLoadBalancerBody {
        pub fn builder() -> crate::load::builder::LoadBalancersPatchLoadBalancerBody {
            Default::default()
        }
    }

    ///`LoadBalancersUpdateLoadBalancerBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "default_pools",
    ///    "fallback_pool",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "adaptive_routing": {
    ///      "$ref": "#/components/schemas/load-balancing_adaptive_routing"
    ///    },
    ///    "country_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_country_pools"
    ///    },
    ///    "default_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_default_pools"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-enabled"
    ///    },
    ///    "fallback_pool": {
    ///      "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///    },
    ///    "location_strategy": {
    ///      "$ref": "#/components/schemas/load-balancing_location_strategy"
    ///    },
    ///    "name": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-name"
    ///    },
    ///    "networks": {
    ///      "$ref": "#/components/schemas/load-balancing_networks"
    ///    },
    ///    "pop_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///    },
    ///    "proxied": {
    ///      "$ref": "#/components/schemas/load-balancing_proxied"
    ///    },
    ///    "random_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_random_steering"
    ///    },
    ///    "region_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_region_pools"
    ///    },
    ///    "rules": {
    ///      "$ref": "#/components/schemas/load-balancing_rules"
    ///    },
    ///    "session_affinity": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity"
    ///    },
    ///    "session_affinity_attributes": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///    },
    ///    "session_affinity_ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity_ttl"
    ///    },
    ///    "steering_policy": {
    ///      "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///    },
    ///    "ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_ttl"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancersUpdateLoadBalancerBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub adaptive_routing: ::std::option::Option<LoadBalancingAdaptiveRouting>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub country_pools: ::std::option::Option<LoadBalancingCountryPools>,
        pub default_pools: LoadBalancingDefaultPools,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingComponentsSchemasEnabled>,
        pub fallback_pool: LoadBalancingFallbackPool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub location_strategy: ::std::option::Option<LoadBalancingLocationStrategy>,
        pub name: LoadBalancingComponentsSchemasName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub networks: ::std::option::Option<LoadBalancingNetworks>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pop_pools: ::std::option::Option<LoadBalancingPopPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<LoadBalancingProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub random_steering: ::std::option::Option<LoadBalancingRandomSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region_pools: ::std::option::Option<LoadBalancingRegionPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rules: ::std::option::Option<LoadBalancingRules>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity: ::std::option::Option<LoadBalancingSessionAffinity>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_attributes:
            ::std::option::Option<LoadBalancingSessionAffinityAttributes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_ttl: ::std::option::Option<LoadBalancingSessionAffinityTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub steering_policy: ::std::option::Option<LoadBalancingSteeringPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<LoadBalancingTtl>,
    }

    impl LoadBalancersUpdateLoadBalancerBody {
        pub fn builder() -> crate::load::builder::LoadBalancersUpdateLoadBalancerBody {
            Default::default()
        }
    }

    ///Controls features that modify the routing of requests to pools and
    /// origins in response to dynamic conditions, such as during the interval
    /// between active health monitoring requests. For example, zero-downtime
    /// failover occurs immediately when an origin becomes unavailable due to
    /// HTTP 521, 522, or 523 response codes. If there is another healthy origin
    /// in the same pool, the request is retried once against this alternate
    /// origin.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Controls features that modify the routing of requests
    /// to pools and origins in response to dynamic conditions, such as during
    /// the interval between active health monitoring requests. For example,
    /// zero-downtime failover occurs immediately when an origin becomes
    /// unavailable due to HTTP 521, 522, or 523 response codes. If there is
    /// another healthy origin in the same pool, the request is retried once
    /// against this alternate origin.",
    ///  "type": "object",
    ///  "properties": {
    ///    "failover_across_pools": {
    ///      "description": "Extends zero-downtime failover of requests to
    /// healthy origins from alternate pools, when no healthy alternate exists
    /// in the same pool, according to the failover order defined by traffic and
    /// origin steering. When set false (the default) zero-downtime failover
    /// will only occur between origins within the same pool. See
    /// `session_affinity_attributes` for control over when sessions are broken
    /// or reassigned.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingAdaptiveRouting {
        ///Extends zero-downtime failover of requests to healthy origins from
        /// alternate pools, when no healthy alternate exists in the same pool,
        /// according to the failover order defined by traffic and origin
        /// steering. When set false (the default) zero-downtime failover will
        /// only occur between origins within the same pool. See
        /// `session_affinity_attributes` for control over when sessions are
        /// broken or reassigned.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failover_across_pools: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for LoadBalancingAdaptiveRouting {
        fn default() -> Self {
            Self {
                failover_across_pools: Default::default(),
            }
        }
    }

    impl LoadBalancingAdaptiveRouting {
        pub fn builder() -> crate::load::builder::LoadBalancingAdaptiveRouting {
            Default::default()
        }
    }

    ///Do not validate the certificate when monitor use HTTPS. This parameter
    /// is currently only valid for HTTP and HTTPS monitors.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Do not validate the certificate when monitor use HTTPS. This parameter is currently only valid for HTTP and HTTPS monitors.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingAllowInsecure(pub bool);

    impl ::std::ops::Deref for LoadBalancingAllowInsecure {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingAllowInsecure> for bool {
        fn from(value: LoadBalancingAllowInsecure) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingAllowInsecure {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingAllowInsecure {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingAllowInsecure {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingAllowInsecure {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingAllowInsecure {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingAnalytics`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "type": "integer"
    ///    },
    ///    "origins": {
    ///      "examples": [
    ///        [
    ///          {
    ///            "address": "198.51.100.4",
    ///            "changed": true,
    ///            "enabled": true,
    ///            "failure_reason": "No failures",
    ///            "healthy": true,
    ///            "ip": "198.51.100.4",
    ///            "name": "some-origin"
    ///          }
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/load-balancing_origin-analytics"
    ///      }
    ///    },
    ///    "pool": {
    ///      "examples": [
    ///        {
    ///          "changed": true,
    ///          "healthy": true,
    ///          "id": "74bc6a8b9b0dda3d651707a2928bad0c",
    ///          "minimum_origins": 1,
    ///          "name": "some-pool"
    ///        }
    ///      ],
    ///      "type": "object"
    ///    },
    ///    "timestamp": {
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingAnalytics {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub origins: ::std::vec::Vec<LoadBalancingOriginAnalytics>,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub pool: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timestamp: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    }

    impl ::std::default::Default for LoadBalancingAnalytics {
        fn default() -> Self {
            Self {
                id: Default::default(),
                origins: Default::default(),
                pool: Default::default(),
                timestamp: Default::default(),
            }
        }
    }

    impl LoadBalancingAnalytics {
        pub fn builder() -> crate::load::builder::LoadBalancingAnalytics {
            Default::default()
        }
    }

    ///`LoadBalancingApiPaginatedResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result_info": {
    ///          "$ref": "#/components/schemas/load-balancing_result_info"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "result_info"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingApiPaginatedResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::serde_json::Value,
        pub result_info: LoadBalancingResultInfo,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingApiPaginatedResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingApiPaginatedResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingApiResponseCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "$ref": "#/components/schemas/load-balancing_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/load-balancing_messages"
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        true
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingApiResponseCommon {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::serde_json::Value,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingApiResponseCommon {
        pub fn builder() -> crate::load::builder::LoadBalancingApiResponseCommon {
            Default::default()
        }
    }

    ///`LoadBalancingApiResponseCommonFailure`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "examples": [
    ///        [
    ///          {
    ///            "code": 7003,
    ///            "message": "No route for the URI"
    ///          }
    ///        ]
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/load-balancing_messages"
    ///        }
    ///      ],
    ///      "minLength": 1
    ///    },
    ///    "messages": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/load-balancing_messages"
    ///        }
    ///      ]
    ///    },
    ///    "result": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        null
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        false
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<LoadBalancingApiResponseCommonFailureErrorsItem>,
        pub messages: LoadBalancingMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingApiResponseCommonFailure {
        pub fn builder() -> crate::load::builder::LoadBalancingApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`LoadBalancingApiResponseCommonFailureErrorsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl LoadBalancingApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::load::builder::LoadBalancingApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`LoadBalancingApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "anyOf": [
    ///            {
    ///              "type": [
    ///                "object",
    ///                "null"
    ///              ]
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingApiResponseSingle {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingApiResponseSingleResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingApiResponseSingle {
        pub fn builder() -> crate::load::builder::LoadBalancingApiResponseSingle {
            Default::default()
        }
    }

    ///`LoadBalancingApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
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
    pub struct LoadBalancingApiResponseSingleResult {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0:
            ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingApiResponseSingleResult {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl LoadBalancingApiResponseSingleResult {
        pub fn builder() -> crate::load::builder::LoadBalancingApiResponseSingleResult {
            Default::default()
        }
    }

    ///A list of regions from which to run health checks. Null means every
    /// Cloudflare data center.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of regions from which to run health checks. Null
    /// means every Cloudflare data center.",
    ///  "examples": [
    ///    [
    ///      "WEU",
    ///      "ENAM"
    ///    ]
    ///  ],
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "description": "WNAM: Western North America, ENAM: Eastern North
    /// America, WEU: Western Europe, EEU: Eastern Europe, NSAM: Northern South
    /// America, SSAM: Southern South America, OC: Oceania, ME: Middle East,
    /// NAF: North Africa, SAF: South Africa, SAS: Southern Asia, SEAS: South
    /// East Asia, NEAS: North East Asia, ALL_REGIONS: all regions (ENTERPRISE
    /// customers only).",
    ///    "type": "string",
    ///    "enum": [
    ///      "WNAM",
    ///      "ENAM",
    ///      "WEU",
    ///      "EEU",
    ///      "NSAM",
    ///      "SSAM",
    ///      "OC",
    ///      "ME",
    ///      "NAF",
    ///      "SAF",
    ///      "SAS",
    ///      "SEAS",
    ///      "NEAS",
    ///      "ALL_REGIONS"
    ///    ],
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingCheckRegions(
        pub ::std::option::Option<::std::vec::Vec<LoadBalancingCheckRegionsInnerItem>>,
    );

    impl ::std::ops::Deref for LoadBalancingCheckRegions {
        type Target = ::std::option::Option<::std::vec::Vec<LoadBalancingCheckRegionsInnerItem>>;
        fn deref(
            &self,
        ) -> &::std::option::Option<::std::vec::Vec<LoadBalancingCheckRegionsInnerItem>> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingCheckRegions>
        for ::std::option::Option<::std::vec::Vec<LoadBalancingCheckRegionsInnerItem>>
    {
        fn from(value: LoadBalancingCheckRegions) -> Self {
            value.0
        }
    }

    ///Whether to enable (the default) this load balancer.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable (the default) this load balancer.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingComponentsSchemasEnabled(pub bool);

    impl ::std::ops::Deref for LoadBalancingComponentsSchemasEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingComponentsSchemasEnabled> for bool {
        fn from(value: LoadBalancingComponentsSchemasEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingComponentsSchemasEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingComponentsSchemasEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingComponentsSchemasEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingComponentsSchemasEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingComponentsSchemasEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingComponentsSchemasIdResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "id": {
    ///              "$ref":
    /// "#/components/schemas/
    /// load-balancing_load-balancer_components-schemas-identifier"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingComponentsSchemasIdResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingComponentsSchemasIdResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingComponentsSchemasIdResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingComponentsSchemasIdResponse {
            Default::default()
        }
    }

    ///`LoadBalancingComponentsSchemasIdResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/
    /// load-balancing_load-balancer_components-schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingComponentsSchemasIdResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<LoadBalancingLoadBalancerComponentsSchemasIdentifier>,
    }

    impl ::std::default::Default for LoadBalancingComponentsSchemasIdResponseResult {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl LoadBalancingComponentsSchemasIdResponseResult {
        pub fn builder() -> crate::load::builder::LoadBalancingComponentsSchemasIdResponseResult {
            Default::default()
        }
    }

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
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
    pub struct LoadBalancingComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: LoadBalancingComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingComponentsSchemasIdentifier {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingComponentsSchemasIdentifier {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for LoadBalancingComponentsSchemasIdentifier {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for LoadBalancingComponentsSchemasIdentifier {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`LoadBalancingComponentsSchemasResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_api-paginated-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_analytics"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingComponentsSchemasResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::std::vec::Vec<LoadBalancingAnalytics>,
        pub result_info: LoadBalancingResultInfo,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingComponentsSchemasResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingComponentsSchemasResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingComponentsSchemasSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "description": "A list of countries and subdivisions mapped to
    /// a region.",
    ///          "examples": [
    ///            {
    ///              "iso_standard": "Country and subdivision codes follow ISO
    /// 3166-1 alpha-2 and ISO 3166-2",
    ///              "regions": [
    ///                {
    ///                  "countries": [
    ///                    {
    ///                      "country_code_a2": "CA",
    ///                      "country_name": "Canada",
    ///                      "country_subdivisions": [
    ///                        {
    ///                          "subdivision_code_a2": "AB",
    ///                          "subdivision_name": "Alberta"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "BC",
    ///                          "subdivision_name": "British Columbia"
    ///                        }
    ///                      ]
    ///                    },
    ///                    {
    ///                      "country_code_a2": "HT",
    ///                      "country_name": "Haiti"
    ///                    },
    ///                    {
    ///                      "country_code_a2": "MX",
    ///                      "country_name": "Mexico"
    ///                    },
    ///                    {
    ///                      "country_code_a2": "US",
    ///                      "country_name": "United States",
    ///                      "country_subdivisions": [
    ///                        {
    ///                          "subdivision_code_a2": "AZ",
    ///                          "subdivision_name": "Arizona"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "CA",
    ///                          "subdivision_name": "California"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "CO",
    ///                          "subdivision_name": "Colorado"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "HI",
    ///                          "subdivision_name": "Hawaii"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "MN",
    ///                          "subdivision_name": "Minnesota"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "MO",
    ///                          "subdivision_name": "Missouri"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "NV",
    ///                          "subdivision_name": "Nevada"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "OR",
    ///                          "subdivision_name": "Oregon"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "TX",
    ///                          "subdivision_name": "Texas"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "UT",
    ///                          "subdivision_name": "Utah"
    ///                        },
    ///                        {
    ///                          "subdivision_code_a2": "WA",
    ///                          "subdivision_name": "Washington"
    ///                        }
    ///                      ]
    ///                    }
    ///                  ],
    ///                  "region_code": "WNAM"
    ///                }
    ///              ]
    ///            }
    ///          ],
    ///          "type": "object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingComponentsSchemasSingleResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingComponentsSchemasSingleResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingComponentsSchemasSingleResponse {
            Default::default()
        }
    }

    ///To be marked unhealthy the monitored origin must fail this healthcheck N
    /// consecutive times.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "To be marked unhealthy the monitored origin must fail
    /// this healthcheck N consecutive times.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingConsecutiveDown(pub i64);

    impl ::std::ops::Deref for LoadBalancingConsecutiveDown {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingConsecutiveDown> for i64 {
        fn from(value: LoadBalancingConsecutiveDown) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingConsecutiveDown {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingConsecutiveDown {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingConsecutiveDown {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingConsecutiveDown {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingConsecutiveDown {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///To be marked healthy the monitored origin must pass this healthcheck N
    /// consecutive times.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "To be marked healthy the monitored origin must pass
    /// this healthcheck N consecutive times.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingConsecutiveUp(pub i64);

    impl ::std::ops::Deref for LoadBalancingConsecutiveUp {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingConsecutiveUp> for i64 {
        fn from(value: LoadBalancingConsecutiveUp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingConsecutiveUp {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingConsecutiveUp {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingConsecutiveUp {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingConsecutiveUp {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingConsecutiveUp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A mapping of country codes to a list of pool IDs (ordered by their
    /// failover priority) for the given country. Any country not explicitly
    /// defined will fall back to using the corresponding region_pool mapping if
    /// it exists else to default_pools.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A mapping of country codes to a list of pool IDs
    /// (ordered by their failover priority) for the given country. Any country
    /// not explicitly defined will fall back to using the corresponding
    /// region_pool mapping if it exists else to default_pools.",
    ///  "examples": [
    ///    {
    ///      "GB": [
    ///        "abd90f38ced07c2e2f4df50b1f61d4194"
    ///      ],
    ///      "US": [
    ///        "de90f38ced07c2e2f4df50b1f61d4194",
    ///        "00920f38ce07c2e2f4df50b1f61d4194"
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "description": "A `string:[string]` object of key-values. Country
    /// code maps to list of pool IDs.",
    ///    "type": "array",
    ///    "items": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingCountryPools(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    );

    impl ::std::ops::Deref for LoadBalancingCountryPools {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingCountryPools>
        for ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >
    {
        fn from(value: LoadBalancingCountryPools) -> Self {
            value.0
        }
    }

    ///A list of pool IDs ordered by their failover priority. Pools defined
    /// here are used by default, or when region_pools are not configured for a
    /// given region.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of pool IDs ordered by their failover priority.
    /// Pools defined here are used by default, or when region_pools are not
    /// configured for a given region.",
    ///  "examples": [
    ///    [
    ///      "17b5962d775c646f3f9725cbc7a53df4",
    ///      "9290f38c5d07c2e2f4df57b1f61d4196",
    ///      "00920f38ce07c2e2f4df50b1f61d4194"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "A pool ID.",
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingDefaultPools(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for LoadBalancingDefaultPools {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingDefaultPools> for ::std::vec::Vec<::std::string::String> {
        fn from(value: LoadBalancingDefaultPools) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for LoadBalancingDefaultPools {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///This field shows up only if the origin is disabled. This field is set
    /// with the time the origin was disabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "This field shows up only if the origin is disabled.
    /// This field is set with the time the origin was disabled.",
    ///  "readOnly": true,
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "computed_optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingDisabledAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for LoadBalancingDisabledAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingDisabledAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: LoadBalancingDisabledAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for LoadBalancingDisabledAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingDisabledAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingDisabledAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingDisabledAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingDisabledAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to enable (the default) or disable this pool. Disabled pools
    /// will not receive traffic and are excluded from health checks. Disabling
    /// a pool will cause any load balancers using it to failover to the next
    /// pool (if any).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable (the default) or disable this pool.
    /// Disabled pools will not receive traffic and are excluded from health
    /// checks. Disabling a pool will cause any load balancers using it to
    /// failover to the next pool (if any).",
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
    pub struct LoadBalancingEnabled(pub bool);

    impl ::std::ops::Deref for LoadBalancingEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingEnabled> for bool {
        fn from(value: LoadBalancingEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Filter options for a particular resource type (pool or origin). Use null
    /// to reset.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Filter options for a particular resource type (pool or
    /// origin). Use null to reset.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "disable": {
    ///      "description": "If set true, disable notifications for this type of
    /// resource (pool or origin).",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    },
    ///    "healthy": {
    ///      "description": "If present, send notifications only for this health
    /// status (e.g. false for only DOWN events). Use null to reset (all
    /// events).",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingFilterOptions(
        pub ::std::option::Option<LoadBalancingFilterOptionsInner>,
    );

    impl ::std::ops::Deref for LoadBalancingFilterOptions {
        type Target = ::std::option::Option<LoadBalancingFilterOptionsInner>;
        fn deref(&self) -> &::std::option::Option<LoadBalancingFilterOptionsInner> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingFilterOptions>
        for ::std::option::Option<LoadBalancingFilterOptionsInner>
    {
        fn from(value: LoadBalancingFilterOptions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<LoadBalancingFilterOptionsInner>>
        for LoadBalancingFilterOptions
    {
        fn from(value: ::std::option::Option<LoadBalancingFilterOptionsInner>) -> Self {
            Self(value)
        }
    }

    ///Filter options for a particular resource type (pool or origin). Use null
    /// to reset.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Filter options for a particular resource type (pool or
    /// origin). Use null to reset.",
    ///  "type": "object",
    ///  "properties": {
    ///    "disable": {
    ///      "description": "If set true, disable notifications for this type of
    /// resource (pool or origin).",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true,
    ///      "x-stainless-terraform-configurability": "optional"
    ///    },
    ///    "healthy": {
    ///      "description": "If present, send notifications only for this health
    /// status (e.g. false for only DOWN events). Use null to reset (all
    /// events).",
    ///      "type": [
    ///        "boolean",
    ///        "null"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingFilterOptionsInner {
        ///If set true, disable notifications for this type of resource (pool
        /// or origin).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disable: ::std::option::Option<bool>,
        ///If present, send notifications only for this health status (e.g.
        /// false for only DOWN events). Use null to reset (all events).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for LoadBalancingFilterOptionsInner {
        fn default() -> Self {
            Self {
                disable: Default::default(),
                healthy: Default::default(),
            }
        }
    }

    impl LoadBalancingFilterOptionsInner {
        pub fn builder() -> crate::load::builder::LoadBalancingFilterOptionsInner {
            Default::default()
        }
    }

    ///Follow redirects if returned by the origin. This parameter is only valid
    /// for HTTP and HTTPS monitors.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Follow redirects if returned by the origin. This
    /// parameter is only valid for HTTP and HTTPS monitors.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingFollowRedirects(pub bool);

    impl ::std::ops::Deref for LoadBalancingFollowRedirects {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingFollowRedirects> for bool {
        fn from(value: LoadBalancingFollowRedirects) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingFollowRedirects {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingFollowRedirects {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingFollowRedirects {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingFollowRedirects {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingFollowRedirects {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The HTTP request headers to send in the health check. It is recommended
    /// you set a Host header by default. The User-Agent header cannot be
    /// overridden. This parameter is only valid for HTTP and HTTPS monitors.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The HTTP request headers to send in the health check.
    /// It is recommended you set a Host header by default. The User-Agent
    /// header cannot be overridden. This parameter is only valid for HTTP and
    /// HTTPS monitors.",
    ///  "examples": [
    ///    {
    ///      "Host": [
    ///        "example.com"
    ///      ],
    ///      "X-App-ID": [
    ///        "abc123"
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "array",
    ///    "items": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingHeader(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    );

    impl ::std::ops::Deref for LoadBalancingHeader {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingHeader>
        for ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >
    {
        fn from(value: LoadBalancingHeader) -> Self {
            value.0
        }
    }

    ///`LoadBalancingHealthDetails`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "description": "A list of regions from which to run health
    /// checks. Null means every Cloudflare data center.",
    ///          "examples": [
    ///            {
    ///              "pool_id": "17b5962d775c646f3f9725cbc7a53df4",
    ///              "pop_health": {
    ///                "Amsterdam, NL": {
    ///                  "healthy": true,
    ///                  "origins": [
    ///                    {
    ///                      "2001:DB8::5": {
    ///                        "failure_reason": "No failures",
    ///                        "healthy": true,
    ///                        "response_code": 401,
    ///                        "rtt": "12.1ms"
    ///                      }
    ///                    }
    ///                  ]
    ///                }
    ///              }
    ///            }
    ///          ],
    ///          "type": "object",
    ///          "properties": {
    ///            "pool_id": {
    ///              "description": "Pool ID.",
    ///              "examples": [
    ///                "17b5962d775c646f3f9725cbc7a53df4"
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            },
    ///            "pop_health": {
    ///              "description": "List of regions and associated health
    /// status.",
    ///              "type": "object",
    ///              "properties": {
    ///                "healthy": {
    ///                  "description": "Whether health check in region is
    /// healthy.",
    ///                  "examples": [
    ///                    true
    ///                  ],
    ///                  "type": "boolean",
    ///                  "x-auditable": true
    ///                },
    ///                "origins": {
    ///                  "type": "array",
    ///                  "items": {
    ///                    "$ref":
    /// "#/components/schemas/load-balancing_origin-health"
    ///                  }
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingHealthDetails {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingHealthDetailsResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingHealthDetails {
        pub fn builder() -> crate::load::builder::LoadBalancingHealthDetails {
            Default::default()
        }
    }

    ///`LoadBalancingHealthDetailsResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pool_id": {
    ///      "description": "Pool ID.",
    ///      "examples": [
    ///        "17b5962d775c646f3f9725cbc7a53df4"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "pop_health": {
    ///      "description": "List of regions and associated health status.",
    ///      "type": "object",
    ///      "properties": {
    ///        "healthy": {
    ///          "description": "Whether health check in region is healthy.",
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "origins": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_origin-health"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingHealthDetailsResult {
        ///Pool ID.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pool_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pop_health: ::std::option::Option<LoadBalancingHealthDetailsResultPopHealth>,
    }

    impl ::std::default::Default for LoadBalancingHealthDetailsResult {
        fn default() -> Self {
            Self {
                pool_id: Default::default(),
                pop_health: Default::default(),
            }
        }
    }

    impl LoadBalancingHealthDetailsResult {
        pub fn builder() -> crate::load::builder::LoadBalancingHealthDetailsResult {
            Default::default()
        }
    }

    ///List of regions and associated health status.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of regions and associated health status.",
    ///  "type": "object",
    ///  "properties": {
    ///    "healthy": {
    ///      "description": "Whether health check in region is healthy.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "origins": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/load-balancing_origin-health"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingHealthDetailsResultPopHealth {
        ///Whether health check in region is healthy.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub origins: ::std::vec::Vec<LoadBalancingOriginHealth>,
    }

    impl ::std::default::Default for LoadBalancingHealthDetailsResultPopHealth {
        fn default() -> Self {
            Self {
                healthy: Default::default(),
                origins: Default::default(),
            }
        }
    }

    impl LoadBalancingHealthDetailsResultPopHealth {
        pub fn builder() -> crate::load::builder::LoadBalancingHealthDetailsResultPopHealth {
            Default::default()
        }
    }

    ///The 'Host' header allows to override the hostname set in the HTTP
    /// request. Current support is 1 'Host' header override per origin.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The 'Host' header allows to override the hostname set
    /// in the HTTP request. Current support is 1 'Host' header override per
    /// origin.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      "example.com"
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingHost(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for LoadBalancingHost {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingHost> for ::std::vec::Vec<::std::string::String> {
        fn from(value: LoadBalancingHost) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for LoadBalancingHost {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`LoadBalancingIdResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/load-balancing_identifier"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingIdResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingIdResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingIdResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingIdResponse {
            Default::default()
        }
    }

    ///`LoadBalancingIdResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/load-balancing_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingIdResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<LoadBalancingIdentifier>,
    }

    impl ::std::default::Default for LoadBalancingIdResponseResult {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl LoadBalancingIdResponseResult {
        pub fn builder() -> crate::load::builder::LoadBalancingIdResponseResult {
            Default::default()
        }
    }

    ///The interval between each health check. Shorter intervals may improve
    /// failover time, but will increase load on the origins as we check from
    /// multiple locations.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The interval between each health check. Shorter
    /// intervals may improve failover time, but will increase load on the
    /// origins as we check from multiple locations.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingInterval(pub i64);

    impl ::std::ops::Deref for LoadBalancingInterval {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingInterval> for i64 {
        fn from(value: LoadBalancingInterval) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingInterval {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingInterval {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingInterval {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingLatitude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The latitude of the data center containing the origins
    /// used in this pool in decimal degrees. If this is set, longitude must
    /// also be set.",
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingLatitude(pub f64);

    impl ::std::ops::Deref for LoadBalancingLatitude {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingLatitude> for f64 {
        fn from(value: LoadBalancingLatitude) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for LoadBalancingLatitude {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingLatitude {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingLatitude {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingLatitude {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingLatitude {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingLoadBalancer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "adaptive_routing": {
    ///      "$ref": "#/components/schemas/load-balancing_adaptive_routing"
    ///    },
    ///    "country_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_country_pools"
    ///    },
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
    ///    },
    ///    "default_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_default_pools"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-enabled"
    ///    },
    ///    "fallback_pool": {
    ///      "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/
    /// load-balancing_load-balancer_components-schemas-identifier"
    ///    },
    ///    "location_strategy": {
    ///      "$ref": "#/components/schemas/load-balancing_location_strategy"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
    ///    },
    ///    "name": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-name"
    ///    },
    ///    "networks": {
    ///      "$ref": "#/components/schemas/load-balancing_networks"
    ///    },
    ///    "pop_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///    },
    ///    "proxied": {
    ///      "$ref": "#/components/schemas/load-balancing_proxied"
    ///    },
    ///    "random_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_random_steering"
    ///    },
    ///    "region_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_region_pools"
    ///    },
    ///    "rules": {
    ///      "$ref": "#/components/schemas/load-balancing_rules"
    ///    },
    ///    "session_affinity": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity"
    ///    },
    ///    "session_affinity_attributes": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///    },
    ///    "session_affinity_ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity_ttl"
    ///    },
    ///    "steering_policy": {
    ///      "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///    },
    ///    "ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_ttl"
    ///    },
    ///    "zone_name": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_components-schemas-zone-name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingLoadBalancer {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub adaptive_routing: ::std::option::Option<LoadBalancingAdaptiveRouting>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub country_pools: ::std::option::Option<LoadBalancingCountryPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<LoadBalancingTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_pools: ::std::option::Option<LoadBalancingDefaultPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingComponentsSchemasEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fallback_pool: ::std::option::Option<LoadBalancingFallbackPool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<LoadBalancingLoadBalancerComponentsSchemasIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub location_strategy: ::std::option::Option<LoadBalancingLocationStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<LoadBalancingTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingComponentsSchemasName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub networks: ::std::option::Option<LoadBalancingNetworks>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pop_pools: ::std::option::Option<LoadBalancingPopPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub proxied: ::std::option::Option<LoadBalancingProxied>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub random_steering: ::std::option::Option<LoadBalancingRandomSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region_pools: ::std::option::Option<LoadBalancingRegionPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rules: ::std::option::Option<LoadBalancingRules>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity: ::std::option::Option<LoadBalancingSessionAffinity>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_attributes:
            ::std::option::Option<LoadBalancingSessionAffinityAttributes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_ttl: ::std::option::Option<LoadBalancingSessionAffinityTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub steering_policy: ::std::option::Option<LoadBalancingSteeringPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<LoadBalancingTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zone_name: ::std::option::Option<LoadBalancingComponentsSchemasZoneName>,
    }

    impl ::std::default::Default for LoadBalancingLoadBalancer {
        fn default() -> Self {
            Self {
                adaptive_routing: Default::default(),
                country_pools: Default::default(),
                created_on: Default::default(),
                default_pools: Default::default(),
                description: Default::default(),
                enabled: Default::default(),
                fallback_pool: Default::default(),
                id: Default::default(),
                location_strategy: Default::default(),
                modified_on: Default::default(),
                name: Default::default(),
                networks: Default::default(),
                pop_pools: Default::default(),
                proxied: Default::default(),
                random_steering: Default::default(),
                region_pools: Default::default(),
                rules: Default::default(),
                session_affinity: Default::default(),
                session_affinity_attributes: Default::default(),
                session_affinity_ttl: Default::default(),
                steering_policy: Default::default(),
                ttl: Default::default(),
                zone_name: Default::default(),
            }
        }
    }

    impl LoadBalancingLoadBalancer {
        pub fn builder() -> crate::load::builder::LoadBalancingLoadBalancer {
            Default::default()
        }
    }

    ///`LoadBalancingLoadBalancerComponentsSchemasResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_api-paginated-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_load-balancer"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingLoadBalancerComponentsSchemasResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::std::vec::Vec<LoadBalancingLoadBalancer>,
        pub result_info: LoadBalancingResultInfo,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingLoadBalancerComponentsSchemasResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingLoadBalancerComponentsSchemasResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingLoadBalancerComponentsSchemasSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/load-balancing_load-balancer"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingLoadBalancerComponentsSchemasSingleResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingLoadBalancer,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingLoadBalancerComponentsSchemasSingleResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingLoadBalancerComponentsSchemasSingleResponse {
            Default::default()
        }
    }

    ///Configures load shedding policies and percentages for the pool.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures load shedding policies and percentages for
    /// the pool.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "default_percent": {
    ///      "description": "The percent of traffic to shed from the pool,
    /// according to the default policy. Applies to new sessions and traffic
    /// without session affinity.",
    ///      "type": "number",
    ///      "maximum": 100.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "default_policy": {
    ///      "description": "The default policy to use when load shedding. A
    /// random policy randomly sheds a given percent of requests. A hash policy
    /// computes a hash over the CF-Connecting-IP address and sheds all requests
    /// originating from a percent of IPs.",
    ///      "type": "string",
    ///      "enum": [
    ///        "random",
    ///        "hash"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "session_percent": {
    ///      "description": "The percent of existing sessions to shed from the
    /// pool, according to the session policy.",
    ///      "type": "number",
    ///      "maximum": 100.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "session_policy": {
    ///      "description": "Only the hash policy is supported for existing
    /// sessions (to avoid exponential decay).",
    ///      "type": "string",
    ///      "enum": [
    ///        "hash"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingLoadShedding(pub ::std::option::Option<LoadBalancingLoadSheddingInner>);

    impl ::std::ops::Deref for LoadBalancingLoadShedding {
        type Target = ::std::option::Option<LoadBalancingLoadSheddingInner>;
        fn deref(&self) -> &::std::option::Option<LoadBalancingLoadSheddingInner> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingLoadShedding>
        for ::std::option::Option<LoadBalancingLoadSheddingInner>
    {
        fn from(value: LoadBalancingLoadShedding) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<LoadBalancingLoadSheddingInner>>
        for LoadBalancingLoadShedding
    {
        fn from(value: ::std::option::Option<LoadBalancingLoadSheddingInner>) -> Self {
            Self(value)
        }
    }

    ///Configures load shedding policies and percentages for the pool.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures load shedding policies and percentages for
    /// the pool.",
    ///  "type": "object",
    ///  "properties": {
    ///    "default_percent": {
    ///      "description": "The percent of traffic to shed from the pool,
    /// according to the default policy. Applies to new sessions and traffic
    /// without session affinity.",
    ///      "type": "number",
    ///      "maximum": 100.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "default_policy": {
    ///      "description": "The default policy to use when load shedding. A
    /// random policy randomly sheds a given percent of requests. A hash policy
    /// computes a hash over the CF-Connecting-IP address and sheds all requests
    /// originating from a percent of IPs.",
    ///      "type": "string",
    ///      "enum": [
    ///        "random",
    ///        "hash"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "session_percent": {
    ///      "description": "The percent of existing sessions to shed from the
    /// pool, according to the session policy.",
    ///      "type": "number",
    ///      "maximum": 100.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "session_policy": {
    ///      "description": "Only the hash policy is supported for existing
    /// sessions (to avoid exponential decay).",
    ///      "type": "string",
    ///      "enum": [
    ///        "hash"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingLoadSheddingInner {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_percent: ::std::option::Option<f64>,
        ///The default policy to use when load shedding. A random policy
        /// randomly sheds a given percent of requests. A hash policy computes a
        /// hash over the CF-Connecting-IP address and sheds all requests
        /// originating from a percent of IPs.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_policy: ::std::option::Option<LoadBalancingLoadSheddingInnerDefaultPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_percent: ::std::option::Option<f64>,
        ///Only the hash policy is supported for existing sessions (to avoid
        /// exponential decay).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_policy: ::std::option::Option<LoadBalancingLoadSheddingInnerSessionPolicy>,
    }

    impl ::std::default::Default for LoadBalancingLoadSheddingInner {
        fn default() -> Self {
            Self {
                default_percent: Default::default(),
                default_policy: Default::default(),
                session_percent: Default::default(),
                session_policy: Default::default(),
            }
        }
    }

    impl LoadBalancingLoadSheddingInner {
        pub fn builder() -> crate::load::builder::LoadBalancingLoadSheddingInner {
            Default::default()
        }
    }

    ///Controls location-based steering for non-proxied requests. See
    /// `steering_policy` to learn how steering is affected.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Controls location-based steering for non-proxied
    /// requests. See `steering_policy` to learn how steering is affected.",
    ///  "type": "object",
    ///  "properties": {
    ///    "mode": {
    ///      "description": "Determines the authoritative location when ECS is
    /// not preferred, does not exist in the request, or its GeoIP lookup is
    /// unsuccessful.\n- `\"pop\"`: Use the Cloudflare PoP location.\n-
    /// `\"resolver_ip\"`: Use the DNS resolver GeoIP location. If the GeoIP
    /// lookup is unsuccessful, use the Cloudflare PoP location.",
    ///      "examples": [
    ///        "resolver_ip"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pop",
    ///        "resolver_ip"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "prefer_ecs": {
    ///      "description": "Whether the EDNS Client Subnet (ECS) GeoIP should
    /// be preferred as the authoritative location.\n- `\"always\"`: Always
    /// prefer ECS.\n- `\"never\"`: Never prefer ECS.\n- `\"proximity\"`: Prefer
    /// ECS only when `steering_policy=\"proximity\"`.\n- `\"geo\"`: Prefer ECS
    /// only when `steering_policy=\"geo\"`.",
    ///      "examples": [
    ///        "always"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "always",
    ///        "never",
    ///        "proximity",
    ///        "geo"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingLocationStrategy {
        ///Determines the authoritative location when ECS is not preferred,
        /// does not exist in the request, or its GeoIP lookup is unsuccessful.
        /// - `"pop"`: Use the Cloudflare PoP location.
        /// - `"resolver_ip"`: Use the DNS resolver GeoIP location. If the GeoIP
        ///   lookup is unsuccessful, use the Cloudflare PoP location.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<LoadBalancingLocationStrategyMode>,
        ///Whether the EDNS Client Subnet (ECS) GeoIP should be preferred as
        /// the authoritative location.
        /// - `"always"`: Always prefer ECS.
        /// - `"never"`: Never prefer ECS.
        /// - `"proximity"`: Prefer ECS only when `steering_policy="proximity"`.
        /// - `"geo"`: Prefer ECS only when `steering_policy="geo"`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub prefer_ecs: ::std::option::Option<LoadBalancingLocationStrategyPreferEcs>,
    }

    impl ::std::default::Default for LoadBalancingLocationStrategy {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                prefer_ecs: Default::default(),
            }
        }
    }

    impl LoadBalancingLocationStrategy {
        pub fn builder() -> crate::load::builder::LoadBalancingLocationStrategy {
            Default::default()
        }
    }

    ///`LoadBalancingLongitude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The longitude of the data center containing the origins
    /// used in this pool in decimal degrees. If this is set, latitude must also
    /// be set.",
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingLongitude(pub f64);

    impl ::std::ops::Deref for LoadBalancingLongitude {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingLongitude> for f64 {
        fn from(value: LoadBalancingLongitude) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for LoadBalancingLongitude {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingLongitude {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingLongitude {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingLongitude {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingLongitude {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingMessages`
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
    pub struct LoadBalancingMessages(pub ::std::vec::Vec<LoadBalancingMessagesItem>);

    impl ::std::ops::Deref for LoadBalancingMessages {
        type Target = ::std::vec::Vec<LoadBalancingMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<LoadBalancingMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingMessages> for ::std::vec::Vec<LoadBalancingMessagesItem> {
        fn from(value: LoadBalancingMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<LoadBalancingMessagesItem>> for LoadBalancingMessages {
        fn from(value: ::std::vec::Vec<LoadBalancingMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`LoadBalancingMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl LoadBalancingMessagesItem {
        pub fn builder() -> crate::load::builder::LoadBalancingMessagesItem {
            Default::default()
        }
    }

    ///The minimum number of origins that must be healthy for this pool to
    /// serve traffic. If the number of healthy origins falls below this number,
    /// the pool will be marked unhealthy and will failover to the next
    /// available pool.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The minimum number of origins that must be healthy for
    /// this pool to serve traffic. If the number of healthy origins falls below
    /// this number, the pool will be marked unhealthy and will failover to the
    /// next available pool.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingMinimumOrigins(pub i64);

    impl ::std::ops::Deref for LoadBalancingMinimumOrigins {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingMinimumOrigins> for i64 {
        fn from(value: LoadBalancingMinimumOrigins) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingMinimumOrigins {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingMinimumOrigins {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingMinimumOrigins {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingMinimumOrigins {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingMinimumOrigins {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingMonitor`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_monitor-editable"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "created_on": {
    ///          "$ref": "#/components/schemas/load-balancing_timestamp"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/load-balancing_identifier"
    ///        },
    ///        "modified_on": {
    ///          "$ref": "#/components/schemas/load-balancing_timestamp"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitor {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_insecure: ::std::option::Option<LoadBalancingAllowInsecure>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_down: ::std::option::Option<LoadBalancingConsecutiveDown>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_up: ::std::option::Option<LoadBalancingConsecutiveUp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<LoadBalancingTimestamp>,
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
        pub id: ::std::option::Option<LoadBalancingIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub interval: ::std::option::Option<LoadBalancingInterval>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub method: ::std::option::Option<LoadBalancingMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<LoadBalancingTimestamp>,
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

    impl ::std::default::Default for LoadBalancingMonitor {
        fn default() -> Self {
            Self {
                allow_insecure: Default::default(),
                consecutive_down: Default::default(),
                consecutive_up: Default::default(),
                created_on: Default::default(),
                description: Default::default(),
                expected_body: Default::default(),
                expected_codes: Default::default(),
                follow_redirects: Default::default(),
                header: Default::default(),
                id: Default::default(),
                interval: Default::default(),
                method: Default::default(),
                modified_on: Default::default(),
                path: Default::default(),
                port: Default::default(),
                probe_zone: Default::default(),
                retries: Default::default(),
                timeout: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl LoadBalancingMonitor {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitor {
            Default::default()
        }
    }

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

    ///`LoadBalancingMonitorGroup`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "id",
    ///    "members"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "description": "The timestamp of when the monitor group was
    /// created",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "A short description of the monitor group",
    ///      "examples": [
    ///        "Primary datacenter monitors"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_group_id"
    ///    },
    ///    "members": {
    ///      "description": "List of monitors in this group",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/load-balancing_monitor-group-member"
    ///      }
    ///    },
    ///    "updated_at": {
    ///      "description": "The timestamp of when the monitor group was last
    /// updated",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroup {
        ///The timestamp of when the monitor group was created
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        ///A short description of the monitor group
        pub description: ::std::string::String,
        pub id: LoadBalancingMonitorGroupId,
        ///List of monitors in this group
        pub members: ::std::vec::Vec<LoadBalancingMonitorGroupMember>,
        ///The timestamp of when the monitor group was last updated
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    }

    impl LoadBalancingMonitorGroup {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroup {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorGroupMember`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "monitor_id",
    ///    "monitoring_only",
    ///    "must_be_healthy"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "description": "The timestamp of when the monitor was added to the
    /// group",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "enabled": {
    ///      "description": "Whether this monitor is enabled in the group",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "monitor_id": {
    ///      "$ref": "#/components/schemas/load-balancing_monitor_id"
    ///    },
    ///    "monitoring_only": {
    ///      "description": "Whether this monitor is used for monitoring only
    /// (does not affect pool health)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "must_be_healthy": {
    ///      "description": "Whether this monitor must be healthy for the pool
    /// to be considered healthy",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "updated_at": {
    ///      "description": "The timestamp of when the monitor group member was
    /// last updated",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroupMember {
        ///The timestamp of when the monitor was added to the group
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        ///Whether this monitor is enabled in the group
        pub enabled: bool,
        pub monitor_id: LoadBalancingMonitorId,
        ///Whether this monitor is used for monitoring only (does not affect
        /// pool health)
        pub monitoring_only: bool,
        ///Whether this monitor must be healthy for the pool to be considered
        /// healthy
        pub must_be_healthy: bool,
        ///The timestamp of when the monitor group member was last updated
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    }

    impl LoadBalancingMonitorGroupMember {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroupMember {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorGroupReferencesResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "description": "List of resources that reference a given
    /// monitor group.",
    ///          "examples": [
    ///            [
    ///              {
    ///                "reference_type": "referrer",
    ///                "resource_id": "17b5962d775c646f3f9725cbc7a53df4",
    ///                "resource_name": "primary-dc-1",
    ///                "resource_type": "pool"
    ///              }
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "properties": {
    ///              "reference_type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "*",
    ///                  "referral",
    ///                  "referrer"
    ///                ],
    ///                "x-auditable": true
    ///              },
    ///              "resource_id": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_name": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_type": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              }
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroupReferencesResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        ///List of resources that reference a given monitor group.
        pub result: ::std::vec::Vec<LoadBalancingMonitorGroupReferencesResponseResultItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorGroupReferencesResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroupReferencesResponse {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorGroupReferencesResponseResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "reference_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "*",
    ///        "referral",
    ///        "referrer"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "resource_id": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_type": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroupReferencesResponseResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_type: ::std::option::Option<
            LoadBalancingMonitorGroupReferencesResponseResultItemReferenceType,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_type: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingMonitorGroupReferencesResponseResultItem {
        fn default() -> Self {
            Self {
                reference_type: Default::default(),
                resource_id: Default::default(),
                resource_name: Default::default(),
                resource_type: Default::default(),
            }
        }
    }

    impl LoadBalancingMonitorGroupReferencesResponseResultItem {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroupReferencesResponseResultItem {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorGroupResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_monitor-group"
    ///          }
    ///        },
    ///        "result_info": {
    ///          "$ref": "#/components/schemas/load-balancing_result_info"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroupResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::std::vec::Vec<LoadBalancingMonitorGroup>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<LoadBalancingResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorGroupResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroupResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorGroupSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/load-balancing_monitor-group"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorGroupSingleResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingMonitorGroup,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorGroupSingleResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorGroupSingleResponse {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorReferencesResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "description": "List of resources that reference a given
    /// monitor.",
    ///          "examples": [
    ///            [
    ///              {
    ///                "reference_type": "referrer",
    ///                "resource_id": "17b5962d775c646f3f9725cbc7a53df4",
    ///                "resource_name": "primary-dc-1",
    ///                "resource_type": "pool"
    ///              }
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "properties": {
    ///              "reference_type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "*",
    ///                  "referral",
    ///                  "referrer"
    ///                ],
    ///                "x-auditable": true
    ///              },
    ///              "resource_id": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_name": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_type": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              }
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorReferencesResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        ///List of resources that reference a given monitor.
        pub result: ::std::vec::Vec<LoadBalancingMonitorReferencesResponseResultItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorReferencesResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorReferencesResponse {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorReferencesResponseResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "reference_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "*",
    ///        "referral",
    ///        "referrer"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "resource_id": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_type": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorReferencesResponseResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_type:
            ::std::option::Option<LoadBalancingMonitorReferencesResponseResultItemReferenceType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_type: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingMonitorReferencesResponseResultItem {
        fn default() -> Self {
            Self {
                reference_type: Default::default(),
                resource_id: Default::default(),
                resource_name: Default::default(),
                resource_type: Default::default(),
            }
        }
    }

    impl LoadBalancingMonitorReferencesResponseResultItem {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorReferencesResponseResultItem {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_api-paginated-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_monitor"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::std::vec::Vec<LoadBalancingMonitor>,
        pub result_info: LoadBalancingResultInfo,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/load-balancing_monitor"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingMonitorResponseSingle {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingMonitorResponseSingleResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingMonitorResponseSingle {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorResponseSingle {
            Default::default()
        }
    }

    ///`LoadBalancingMonitorResponseSingleResult`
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
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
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
    ///    "id": {
    ///      "$ref": "#/components/schemas/load-balancing_identifier"
    ///    },
    ///    "interval": {
    ///      "$ref": "#/components/schemas/load-balancing_interval"
    ///    },
    ///    "method": {
    ///      "$ref": "#/components/schemas/load-balancing_method"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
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
    pub struct LoadBalancingMonitorResponseSingleResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_insecure: ::std::option::Option<LoadBalancingAllowInsecure>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_down: ::std::option::Option<LoadBalancingConsecutiveDown>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_up: ::std::option::Option<LoadBalancingConsecutiveUp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<LoadBalancingTimestamp>,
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
        pub id: ::std::option::Option<LoadBalancingIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub interval: ::std::option::Option<LoadBalancingInterval>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub method: ::std::option::Option<LoadBalancingMethod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<LoadBalancingTimestamp>,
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

    impl ::std::default::Default for LoadBalancingMonitorResponseSingleResult {
        fn default() -> Self {
            Self {
                allow_insecure: Default::default(),
                consecutive_down: Default::default(),
                consecutive_up: Default::default(),
                created_on: Default::default(),
                description: Default::default(),
                expected_body: Default::default(),
                expected_codes: Default::default(),
                follow_redirects: Default::default(),
                header: Default::default(),
                id: Default::default(),
                interval: Default::default(),
                method: Default::default(),
                modified_on: Default::default(),
                path: Default::default(),
                port: Default::default(),
                probe_zone: Default::default(),
                retries: Default::default(),
                timeout: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl LoadBalancingMonitorResponseSingleResult {
        pub fn builder() -> crate::load::builder::LoadBalancingMonitorResponseSingleResult {
            Default::default()
        }
    }

    ///List of networks where Load Balancer or Pool is enabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of networks where Load Balancer or Pool is
    /// enabled.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      [
    ///        "cloudflare",
    ///        "jdcloud"
    ///      ]
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true,
    ///    "x-stainless-terraform-configurability": "computed_optional"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingNetworks(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for LoadBalancingNetworks {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingNetworks> for ::std::vec::Vec<::std::string::String> {
        fn from(value: LoadBalancingNetworks) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for LoadBalancingNetworks {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///Filter pool and origin health notifications by resource type or health
    /// status. Use null to reset.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Filter pool and origin health notifications by resource
    /// type or health status. Use null to reset.",
    ///  "examples": [
    ///    {
    ///      "origin": {
    ///        "disable": true
    ///      },
    ///      "pool": {
    ///        "healthy": false
    ///      }
    ///    }
    ///  ],
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "origin": {
    ///      "$ref": "#/components/schemas/load-balancing_filter_options"
    ///    },
    ///    "pool": {
    ///      "$ref": "#/components/schemas/load-balancing_filter_options"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingNotificationFilter(
        pub ::std::option::Option<LoadBalancingNotificationFilterInner>,
    );

    impl ::std::ops::Deref for LoadBalancingNotificationFilter {
        type Target = ::std::option::Option<LoadBalancingNotificationFilterInner>;
        fn deref(&self) -> &::std::option::Option<LoadBalancingNotificationFilterInner> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingNotificationFilter>
        for ::std::option::Option<LoadBalancingNotificationFilterInner>
    {
        fn from(value: LoadBalancingNotificationFilter) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<LoadBalancingNotificationFilterInner>>
        for LoadBalancingNotificationFilter
    {
        fn from(value: ::std::option::Option<LoadBalancingNotificationFilterInner>) -> Self {
            Self(value)
        }
    }

    ///Filter pool and origin health notifications by resource type or health
    /// status. Use null to reset.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Filter pool and origin health notifications by resource
    /// type or health status. Use null to reset.",
    ///  "examples": [
    ///    {
    ///      "origin": {
    ///        "disable": true
    ///      },
    ///      "pool": {
    ///        "healthy": false
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "properties": {
    ///    "origin": {
    ///      "$ref": "#/components/schemas/load-balancing_filter_options"
    ///    },
    ///    "pool": {
    ///      "$ref": "#/components/schemas/load-balancing_filter_options"
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingNotificationFilterInner {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin: ::std::option::Option<LoadBalancingFilterOptions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pool: ::std::option::Option<LoadBalancingFilterOptions>,
    }

    impl ::std::default::Default for LoadBalancingNotificationFilterInner {
        fn default() -> Self {
            Self {
                origin: Default::default(),
                pool: Default::default(),
            }
        }
    }

    impl LoadBalancingNotificationFilterInner {
        pub fn builder() -> crate::load::builder::LoadBalancingNotificationFilterInner {
            Default::default()
        }
    }

    ///`LoadBalancingOrigin`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "address": {
    ///      "$ref": "#/components/schemas/load-balancing_address"
    ///    },
    ///    "disabled_at": {
    ///      "$ref": "#/components/schemas/load-balancing_disabled_at"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-enabled"
    ///    },
    ///    "header": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-header"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-name"
    ///    },
    ///    "port": {
    ///      "$ref": "#/components/schemas/load-balancing_origin_port"
    ///    },
    ///    "virtual_network_id": {
    ///      "$ref": "#/components/schemas/load-balancing_virtual_network_id"
    ///    },
    ///    "weight": {
    ///      "$ref": "#/components/schemas/load-balancing_weight"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOrigin {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address: ::std::option::Option<LoadBalancingAddress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled_at: ::std::option::Option<LoadBalancingDisabledAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingSchemasEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub header: ::std::option::Option<LoadBalancingSchemasHeader>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingSchemasName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<LoadBalancingOriginPort>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub virtual_network_id: ::std::option::Option<LoadBalancingVirtualNetworkId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub weight: ::std::option::Option<LoadBalancingWeight>,
    }

    impl ::std::default::Default for LoadBalancingOrigin {
        fn default() -> Self {
            Self {
                address: Default::default(),
                disabled_at: Default::default(),
                enabled: Default::default(),
                header: Default::default(),
                name: Default::default(),
                port: Default::default(),
                virtual_network_id: Default::default(),
                weight: Default::default(),
            }
        }
    }

    impl LoadBalancingOrigin {
        pub fn builder() -> crate::load::builder::LoadBalancingOrigin {
            Default::default()
        }
    }

    ///`LoadBalancingOriginAnalytics`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "address": {
    ///      "$ref": "#/components/schemas/load-balancing_address"
    ///    },
    ///    "changed": {
    ///      "$ref": "#/components/schemas/load-balancing_origin-changed"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-enabled"
    ///    },
    ///    "failure_reason": {
    ///      "$ref": "#/components/schemas/load-balancing_origin-failure-reason"
    ///    },
    ///    "healthy": {
    ///      "$ref": "#/components/schemas/load-balancing_origin-healthy_alt"
    ///    },
    ///    "ip": {
    ///      "$ref": "#/components/schemas/load-balancing_origin-ip"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOriginAnalytics {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address: ::std::option::Option<LoadBalancingAddress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub changed: ::std::option::Option<LoadBalancingOriginChanged>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingSchemasEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failure_reason: ::std::option::Option<LoadBalancingOriginFailureReason>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<LoadBalancingOriginHealthyAlt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ip: ::std::option::Option<LoadBalancingOriginIp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingSchemasName>,
    }

    impl ::std::default::Default for LoadBalancingOriginAnalytics {
        fn default() -> Self {
            Self {
                address: Default::default(),
                changed: Default::default(),
                enabled: Default::default(),
                failure_reason: Default::default(),
                healthy: Default::default(),
                ip: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl LoadBalancingOriginAnalytics {
        pub fn builder() -> crate::load::builder::LoadBalancingOriginAnalytics {
            Default::default()
        }
    }

    ///Whether the origin has changed health status.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the origin has changed health status.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOriginChanged(pub bool);

    impl ::std::ops::Deref for LoadBalancingOriginChanged {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOriginChanged> for bool {
        fn from(value: LoadBalancingOriginChanged) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingOriginChanged {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingOriginChanged {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingOriginChanged {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingOriginChanged {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingOriginChanged {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingOriginHealth`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ip": {
    ///      "type": "object",
    ///      "properties": {
    ///        "failure_reason": {
    ///          "description": "Failure reason.",
    ///          "examples": [
    ///            "No failure reasons"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "healthy": {
    ///          "description": "Origin health status.",
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "response_code": {
    ///          "description": "Response code from origin health check.",
    ///          "examples": [
    ///            200
    ///          ],
    ///          "type": "number",
    ///          "x-auditable": true
    ///        },
    ///        "rtt": {
    ///          "description": "Origin RTT (Round Trip Time) response.",
    ///          "examples": [
    ///            "201.5ms"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOriginHealth {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ip: ::std::option::Option<LoadBalancingOriginHealthIp>,
    }

    impl ::std::default::Default for LoadBalancingOriginHealth {
        fn default() -> Self {
            Self {
                ip: Default::default(),
            }
        }
    }

    impl LoadBalancingOriginHealth {
        pub fn builder() -> crate::load::builder::LoadBalancingOriginHealth {
            Default::default()
        }
    }

    ///The origin ipv4/ipv6 address or domain name mapped to its health data.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The origin ipv4/ipv6 address or domain name mapped to
    /// its health data.",
    ///  "examples": [
    ///    {
    ///      "failure_reason": "No failures",
    ///      "healthy": true,
    ///      "response_code": 200,
    ///      "rtt": "66ms"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "properties": {
    ///    "failure_reason": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "healthy": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "response_code": {
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "rtt": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOriginHealthData {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failure_reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub response_code: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rtt: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingOriginHealthData {
        fn default() -> Self {
            Self {
                failure_reason: Default::default(),
                healthy: Default::default(),
                response_code: Default::default(),
                rtt: Default::default(),
            }
        }
    }

    impl LoadBalancingOriginHealthData {
        pub fn builder() -> crate::load::builder::LoadBalancingOriginHealthData {
            Default::default()
        }
    }

    ///`LoadBalancingOriginHealthIp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "failure_reason": {
    ///      "description": "Failure reason.",
    ///      "examples": [
    ///        "No failure reasons"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "healthy": {
    ///      "description": "Origin health status.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "response_code": {
    ///      "description": "Response code from origin health check.",
    ///      "examples": [
    ///        200
    ///      ],
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "rtt": {
    ///      "description": "Origin RTT (Round Trip Time) response.",
    ///      "examples": [
    ///        "201.5ms"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOriginHealthIp {
        ///Failure reason.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failure_reason: ::std::option::Option<::std::string::String>,
        ///Origin health status.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub response_code: ::std::option::Option<f64>,
        ///Origin RTT (Round Trip Time) response.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rtt: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingOriginHealthIp {
        fn default() -> Self {
            Self {
                failure_reason: Default::default(),
                healthy: Default::default(),
                response_code: Default::default(),
                rtt: Default::default(),
            }
        }
    }

    impl LoadBalancingOriginHealthIp {
        pub fn builder() -> crate::load::builder::LoadBalancingOriginHealthIp {
            Default::default()
        }
    }

    ///If true, filter events where the origin status is healthy. If false,
    /// filter events where the origin status is unhealthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If true, filter events where the origin status is healthy. If false, filter events where the origin status is unhealthy.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOriginHealthy(pub bool);

    impl ::std::ops::Deref for LoadBalancingOriginHealthy {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOriginHealthy> for bool {
        fn from(value: LoadBalancingOriginHealthy) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingOriginHealthy {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingOriginHealthy {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingOriginHealthy {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingOriginHealthy {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingOriginHealthy {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether the origin is reported as healthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the origin is reported as healthy.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOriginHealthyAlt(pub bool);

    impl ::std::ops::Deref for LoadBalancingOriginHealthyAlt {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOriginHealthyAlt> for bool {
        fn from(value: LoadBalancingOriginHealthyAlt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingOriginHealthyAlt {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingOriginHealthyAlt {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingOriginHealthyAlt {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingOriginHealthyAlt {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingOriginHealthyAlt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The port for upstream connections. A value of 0 means the default port
    /// for the protocol will be used.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The port for upstream connections. A value of 0 means
    /// the default port for the protocol will be used.",
    ///  "type": "integer"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOriginPort(pub i64);

    impl ::std::ops::Deref for LoadBalancingOriginPort {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOriginPort> for i64 {
        fn from(value: LoadBalancingOriginPort) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingOriginPort {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingOriginPort {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingOriginPort {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingOriginPort {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingOriginPort {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Configures origin steering for the pool. Controls how origins are
    /// selected for new sessions and traffic without session affinity.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures origin steering for the pool. Controls how
    /// origins are selected for new sessions and traffic without session
    /// affinity.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "policy": {
    ///      "description": "The type of origin steering policy to use.\n-
    /// `\"random\"`: Select an origin randomly.\n- `\"hash\"`: Select an origin
    /// by computing a hash over the CF-Connecting-IP address.\n-
    /// `\"least_outstanding_requests\"`: Select an origin by taking into
    /// consideration origin weights, as well as each origin's number of
    /// outstanding requests. Origins with more pending requests are weighted
    /// proportionately less relative to others.\n- `\"least_connections\"`:
    /// Select an origin by taking into consideration origin weights, as well as
    /// each origin's number of open connections. Origins with more open
    /// connections are weighted proportionately less relative to others.
    /// Supported for HTTP/1 and HTTP/2 connections.",
    ///      "type": "string",
    ///      "enum": [
    ///        "random",
    ///        "hash",
    ///        "least_outstanding_requests",
    ///        "least_connections"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOriginSteering(
        pub ::std::option::Option<LoadBalancingOriginSteeringInner>,
    );

    impl ::std::ops::Deref for LoadBalancingOriginSteering {
        type Target = ::std::option::Option<LoadBalancingOriginSteeringInner>;
        fn deref(&self) -> &::std::option::Option<LoadBalancingOriginSteeringInner> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOriginSteering>
        for ::std::option::Option<LoadBalancingOriginSteeringInner>
    {
        fn from(value: LoadBalancingOriginSteering) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<LoadBalancingOriginSteeringInner>>
        for LoadBalancingOriginSteering
    {
        fn from(value: ::std::option::Option<LoadBalancingOriginSteeringInner>) -> Self {
            Self(value)
        }
    }

    ///Configures origin steering for the pool. Controls how origins are
    /// selected for new sessions and traffic without session affinity.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures origin steering for the pool. Controls how
    /// origins are selected for new sessions and traffic without session
    /// affinity.",
    ///  "type": "object",
    ///  "properties": {
    ///    "policy": {
    ///      "description": "The type of origin steering policy to use.\n-
    /// `\"random\"`: Select an origin randomly.\n- `\"hash\"`: Select an origin
    /// by computing a hash over the CF-Connecting-IP address.\n-
    /// `\"least_outstanding_requests\"`: Select an origin by taking into
    /// consideration origin weights, as well as each origin's number of
    /// outstanding requests. Origins with more pending requests are weighted
    /// proportionately less relative to others.\n- `\"least_connections\"`:
    /// Select an origin by taking into consideration origin weights, as well as
    /// each origin's number of open connections. Origins with more open
    /// connections are weighted proportionately less relative to others.
    /// Supported for HTTP/1 and HTTP/2 connections.",
    ///      "type": "string",
    ///      "enum": [
    ///        "random",
    ///        "hash",
    ///        "least_outstanding_requests",
    ///        "least_connections"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingOriginSteeringInner {
        ///The type of origin steering policy to use.
        /// - `"random"`: Select an origin randomly.
        /// - `"hash"`: Select an origin by computing a hash over the
        ///   CF-Connecting-IP address.
        /// - `"least_outstanding_requests"`: Select an origin by taking into
        ///   consideration origin weights, as well as each origin's number of
        ///   outstanding requests. Origins with more pending requests are
        ///   weighted proportionately less relative to others.
        /// - `"least_connections"`: Select an origin by taking into
        ///   consideration origin weights, as well as each origin's number of
        ///   open connections. Origins with more open connections are weighted
        ///   proportionately less relative to others. Supported for HTTP/1 and
        ///   HTTP/2 connections.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub policy: ::std::option::Option<LoadBalancingOriginSteeringInnerPolicy>,
    }

    impl ::std::default::Default for LoadBalancingOriginSteeringInner {
        fn default() -> Self {
            Self {
                policy: Default::default(),
            }
        }
    }

    impl LoadBalancingOriginSteeringInner {
        pub fn builder() -> crate::load::builder::LoadBalancingOriginSteeringInner {
            Default::default()
        }
    }

    ///The list of origins within this pool. Traffic directed at this pool is
    /// balanced across all currently healthy origins, provided the pool itself
    /// is healthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The list of origins within this pool. Traffic directed
    /// at this pool is balanced across all currently healthy origins, provided
    /// the pool itself is healthy.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/load-balancing_origin"
    ///  },
    ///  "x-stainless-collection-type": "set"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingOrigins(pub ::std::vec::Vec<LoadBalancingOrigin>);

    impl ::std::ops::Deref for LoadBalancingOrigins {
        type Target = ::std::vec::Vec<LoadBalancingOrigin>;
        fn deref(&self) -> &::std::vec::Vec<LoadBalancingOrigin> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingOrigins> for ::std::vec::Vec<LoadBalancingOrigin> {
        fn from(value: LoadBalancingOrigins) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<LoadBalancingOrigin>> for LoadBalancingOrigins {
        fn from(value: ::std::vec::Vec<LoadBalancingOrigin>) -> Self {
            Self(value)
        }
    }

    ///`LoadBalancingPool`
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
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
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
    ///    "id": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-identifier"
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
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/load-balancing_timestamp"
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
    pub struct LoadBalancingPool {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub check_regions: ::std::option::Option<LoadBalancingCheckRegions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<LoadBalancingTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled_at: ::std::option::Option<LoadBalancingSchemasDisabledAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<LoadBalancingEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<LoadBalancingSchemasIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub latitude: ::std::option::Option<LoadBalancingLatitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub load_shedding: ::std::option::Option<LoadBalancingLoadShedding>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub longitude: ::std::option::Option<LoadBalancingLongitude>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minimum_origins: ::std::option::Option<LoadBalancingMinimumOrigins>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<LoadBalancingTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor: ::std::option::Option<LoadBalancingMonitorId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub monitor_group: ::std::option::Option<LoadBalancingMonitorGroupId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub networks: ::std::option::Option<LoadBalancingNetworks>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_email: ::std::option::Option<LoadBalancingNotificationEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notification_filter: ::std::option::Option<LoadBalancingNotificationFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin_steering: ::std::option::Option<LoadBalancingOriginSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origins: ::std::option::Option<LoadBalancingOrigins>,
    }

    impl ::std::default::Default for LoadBalancingPool {
        fn default() -> Self {
            Self {
                check_regions: Default::default(),
                created_on: Default::default(),
                description: Default::default(),
                disabled_at: Default::default(),
                enabled: Default::default(),
                id: Default::default(),
                latitude: Default::default(),
                load_shedding: Default::default(),
                longitude: Default::default(),
                minimum_origins: Default::default(),
                modified_on: Default::default(),
                monitor: Default::default(),
                monitor_group: Default::default(),
                name: Default::default(),
                networks: Default::default(),
                notification_email: Default::default(),
                notification_filter: Default::default(),
                origin_steering: Default::default(),
                origins: Default::default(),
            }
        }
    }

    impl LoadBalancingPool {
        pub fn builder() -> crate::load::builder::LoadBalancingPool {
            Default::default()
        }
    }

    ///`LoadBalancingPoolsReferencesResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "description": "List of resources that reference a given
    /// pool.",
    ///          "examples": [
    ///            [
    ///              {
    ///                "reference_type": "referrer",
    ///                "resource_id": "699d98642c564d2e855e9661899b7252",
    ///                "resource_name": "www.example.com",
    ///                "resource_type": "load_balancer"
    ///              },
    ///              {
    ///                "reference_type": "referral",
    ///                "resource_id": "f1aba936b94213e5b8dca0c0dbf1f9cc",
    ///                "resource_name": "Login page monitor",
    ///                "resource_type": "monitor"
    ///              }
    ///            ]
    ///          ],
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "properties": {
    ///              "reference_type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "*",
    ///                  "referral",
    ///                  "referrer"
    ///                ],
    ///                "x-auditable": true
    ///              },
    ///              "resource_id": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_name": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              },
    ///              "resource_type": {
    ///                "type": "string",
    ///                "x-auditable": true
    ///              }
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPoolsReferencesResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        ///List of resources that reference a given pool.
        pub result: ::std::vec::Vec<LoadBalancingPoolsReferencesResponseResultItem>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingPoolsReferencesResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingPoolsReferencesResponse {
            Default::default()
        }
    }

    ///`LoadBalancingPoolsReferencesResponseResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "reference_type": {
    ///      "type": "string",
    ///      "enum": [
    ///        "*",
    ///        "referral",
    ///        "referrer"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "resource_id": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_type": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPoolsReferencesResponseResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_type:
            ::std::option::Option<LoadBalancingPoolsReferencesResponseResultItemReferenceType>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_type: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for LoadBalancingPoolsReferencesResponseResultItem {
        fn default() -> Self {
            Self {
                reference_type: Default::default(),
                resource_id: Default::default(),
                resource_name: Default::default(),
                resource_type: Default::default(),
            }
        }
    }

    impl LoadBalancingPoolsReferencesResponseResultItem {
        pub fn builder() -> crate::load::builder::LoadBalancingPoolsReferencesResponseResultItem {
            Default::default()
        }
    }

    ///Enterprise only: A mapping of Cloudflare PoP identifiers to a list of
    /// pool IDs (ordered by their failover priority) for the PoP (datacenter).
    /// Any PoPs not explicitly defined will fall back to using the
    /// corresponding country_pool, then region_pool mapping if it exists else
    /// to default_pools.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Enterprise only: A mapping of Cloudflare PoP
    /// identifiers to a list of pool IDs (ordered by their failover priority)
    /// for the PoP (datacenter). Any PoPs not explicitly defined will fall back
    /// to using the corresponding country_pool, then region_pool mapping if it
    /// exists else to default_pools.",
    ///  "examples": [
    ///    {
    ///      "LAX": [
    ///        "de90f38ced07c2e2f4df50b1f61d4194",
    ///        "9290f38c5d07c2e2f4df57b1f61d4196"
    ///      ],
    ///      "LHR": [
    ///        "abd90f38ced07c2e2f4df50b1f61d4194",
    ///        "f9138c5d07c2e2f4df57b1f61d4196"
    ///      ],
    ///      "SJC": [
    ///        "00920f38ce07c2e2f4df50b1f61d4194"
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "description": "A `string:[string]` object of key-values. PoP code
    /// maps to list of pool IDs.",
    ///    "type": "array",
    ///    "items": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingPopPools(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    );

    impl ::std::ops::Deref for LoadBalancingPopPools {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingPopPools>
        for ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >
    {
        fn from(value: LoadBalancingPopPools) -> Self {
            value.0
        }
    }

    ///The port number to connect to for the health check. Required for TCP,
    /// UDP, and SMTP checks. HTTP and HTTPS checks should only define the port
    /// when using a non-standard port (HTTP: default 80, HTTPS: default 443).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The port number to connect to for the health check.
    /// Required for TCP, UDP, and SMTP checks. HTTP and HTTPS checks should
    /// only define the port when using a non-standard port (HTTP: default 80,
    /// HTTPS: default 443).",
    ///  "type": [
    ///    "integer",
    ///    "null"
    ///  ],
    ///  "x-auditable": true,
    ///  "x-stainless-terraform-configurability": "optional"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingPort(pub ::std::option::Option<i64>);

    impl ::std::ops::Deref for LoadBalancingPort {
        type Target = ::std::option::Option<i64>;
        fn deref(&self) -> &::std::option::Option<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingPort> for ::std::option::Option<i64> {
        fn from(value: LoadBalancingPort) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<i64>> for LoadBalancingPort {
        fn from(value: ::std::option::Option<i64>) -> Self {
            Self(value)
        }
    }

    ///`LoadBalancingPreviewResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "pools": {
    ///              "description": "Monitored pool IDs mapped to their
    /// respective names.",
    ///              "examples": [
    ///                {
    ///                  "abwlnp5jbqn45ecgxd03erbgtxtqai0d": "WNAM Datacenter",
    ///                  "ve8h9lrcip5n5bbga9yqmdws28ay5d0l": "EEU Datacenter"
    ///                }
    ///              ],
    ///              "type": "object",
    ///              "additionalProperties": {
    ///                "description": "The pool name associated with the pool
    /// ID.",
    ///                "type": "string",
    ///                "x-auditable": true
    ///              }
    ///            },
    ///            "preview_id": {
    ///              "$ref": "#/components/schemas/load-balancing_identifier"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPreviewResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingPreviewResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingPreviewResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingPreviewResponse {
            Default::default()
        }
    }

    ///`LoadBalancingPreviewResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pools": {
    ///      "description": "Monitored pool IDs mapped to their respective
    /// names.",
    ///      "examples": [
    ///        {
    ///          "abwlnp5jbqn45ecgxd03erbgtxtqai0d": "WNAM Datacenter",
    ///          "ve8h9lrcip5n5bbga9yqmdws28ay5d0l": "EEU Datacenter"
    ///        }
    ///      ],
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "description": "The pool name associated with the pool ID.",
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    },
    ///    "preview_id": {
    ///      "$ref": "#/components/schemas/load-balancing_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPreviewResponseResult {
        ///Monitored pool IDs mapped to their respective names.
        #[serde(
            default,
            skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
        )]
        pub pools: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preview_id: ::std::option::Option<LoadBalancingIdentifier>,
    }

    impl ::std::default::Default for LoadBalancingPreviewResponseResult {
        fn default() -> Self {
            Self {
                pools: Default::default(),
                preview_id: Default::default(),
            }
        }
    }

    impl LoadBalancingPreviewResponseResult {
        pub fn builder() -> crate::load::builder::LoadBalancingPreviewResponseResult {
            Default::default()
        }
    }

    ///Resulting health data from a preview operation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Resulting health data from a preview operation.",
    ///  "examples": [
    ///    {
    ///      "abwlnp5jbqn45ecgxd03erbgtxtqai0d": {
    ///        "healthy": true,
    ///        "origins": [
    ///          {
    ///            "originone.example.com.": {
    ///              "failure_reason": "No failures",
    ///              "healthy": true,
    ///              "response_code": 200,
    ///              "rtt": "66ms"
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "type": "object",
    ///    "properties": {
    ///      "healthy": {
    ///        "type": "boolean",
    ///        "x-auditable": true
    ///      },
    ///      "origins": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "object",
    ///          "maxProperties": 1,
    ///          "minProperties": 1,
    ///          "additionalProperties": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_origin_health_data"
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
    pub struct LoadBalancingPreviewResult(
        pub ::std::collections::HashMap<::std::string::String, LoadBalancingPreviewResultValue>,
    );

    impl ::std::ops::Deref for LoadBalancingPreviewResult {
        type Target =
            ::std::collections::HashMap<::std::string::String, LoadBalancingPreviewResultValue>;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<::std::string::String, LoadBalancingPreviewResultValue>
        {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingPreviewResult>
        for ::std::collections::HashMap<::std::string::String, LoadBalancingPreviewResultValue>
    {
        fn from(value: LoadBalancingPreviewResult) -> Self {
            value.0
        }
    }

    ///`LoadBalancingPreviewResultResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/load-balancing_preview_result"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPreviewResultResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingPreviewResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingPreviewResultResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingPreviewResultResponse {
            Default::default()
        }
    }

    ///`LoadBalancingPreviewResultValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "healthy": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "origins": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "maxProperties": 1,
    ///        "minProperties": 1,
    ///        "additionalProperties": {
    ///          "$ref":
    /// "#/components/schemas/load-balancing_origin_health_data"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingPreviewResultValue {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub healthy: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub origins: ::std::vec::Vec<
            ::std::collections::HashMap<::std::string::String, LoadBalancingOriginHealthData>,
        >,
    }

    impl ::std::default::Default for LoadBalancingPreviewResultValue {
        fn default() -> Self {
            Self {
                healthy: Default::default(),
                origins: Default::default(),
            }
        }
    }

    impl LoadBalancingPreviewResultValue {
        pub fn builder() -> crate::load::builder::LoadBalancingPreviewResultValue {
            Default::default()
        }
    }

    ///Whether the hostname should be gray clouded (false) or orange clouded
    /// (true).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the hostname should be gray clouded (false) or
    /// orange clouded (true).",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingProxied(pub bool);

    impl ::std::ops::Deref for LoadBalancingProxied {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingProxied> for bool {
        fn from(value: LoadBalancingProxied) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingProxied {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingProxied {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingProxied {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingProxied {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingProxied {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Configures pool weights.
    /// - `steering_policy="random"`: A random pool is selected with probability
    ///   proportional to pool weights.
    /// - `steering_policy="least_outstanding_requests"`: Use pool weights to
    ///   scale each pool's outstanding requests.
    /// - `steering_policy="least_connections"`: Use pool weights to scale each
    ///   pool's open connections.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures pool weights.\n-
    /// `steering_policy=\"random\"`: A random pool is selected with probability
    /// proportional to pool weights.\n-
    /// `steering_policy=\"least_outstanding_requests\"`: Use pool weights to
    /// scale each pool's outstanding requests.\n-
    /// `steering_policy=\"least_connections\"`: Use pool weights to scale each
    /// pool's open connections.",
    ///  "type": "object",
    ///  "properties": {
    ///    "default_weight": {
    ///      "description": "The default weight for pools in the load balancer
    /// that are not specified in the pool_weights map.",
    ///      "examples": [
    ///        0.2
    ///      ],
    ///      "type": "number",
    ///      "multipleOf": 0.1,
    ///      "maximum": 1.0,
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "pool_weights": {
    ///      "description": "A mapping of pool IDs to custom weights. The weight
    /// is relative to other pools in the load balancer.",
    ///      "examples": [
    ///        {
    ///          "9290f38c5d07c2e2f4df57b1f61d4196": 0.5,
    ///          "de90f38ced07c2e2f4df50b1f61d4194": 0.3
    ///        }
    ///      ],
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "number",
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingRandomSteering {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_weight: ::std::option::Option<f64>,
        ///A mapping of pool IDs to custom weights. The weight is relative to
        /// other pools in the load balancer.
        #[serde(
            default,
            skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
        )]
        pub pool_weights: ::std::collections::HashMap<::std::string::String, f64>,
    }

    impl ::std::default::Default for LoadBalancingRandomSteering {
        fn default() -> Self {
            Self {
                default_weight: Default::default(),
                pool_weights: Default::default(),
            }
        }
    }

    impl LoadBalancingRandomSteering {
        pub fn builder() -> crate::load::builder::LoadBalancingRandomSteering {
            Default::default()
        }
    }

    ///`LoadBalancingRegionComponentsSchemasResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingRegionComponentsSchemasResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingRegionComponentsSchemasResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingRegionComponentsSchemasResponseCollection {
            Default::default()
        }
    }

    ///A mapping of region codes to a list of pool IDs (ordered by their
    /// failover priority) for the given region. Any regions not explicitly
    /// defined will fall back to using default_pools.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A mapping of region codes to a list of pool IDs
    /// (ordered by their failover priority) for the given region. Any regions
    /// not explicitly defined will fall back to using default_pools.",
    ///  "examples": [
    ///    {
    ///      "ENAM": [
    ///        "00920f38ce07c2e2f4df50b1f61d4194"
    ///      ],
    ///      "WNAM": [
    ///        "de90f38ced07c2e2f4df50b1f61d4194",
    ///        "9290f38c5d07c2e2f4df57b1f61d4196"
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "description": "A `string:[string]` object of key-values. Region code
    /// maps to list of pool IDs.",
    ///    "type": "array",
    ///    "items": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingRegionPools(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    );

    impl ::std::ops::Deref for LoadBalancingRegionPools {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRegionPools>
        for ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >
    {
        fn from(value: LoadBalancingRegionPools) -> Self {
            value.0
        }
    }

    ///A reference to a load balancer resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A reference to a load balancer resource.",
    ///  "type": "object",
    ///  "properties": {
    ///    "reference_type": {
    ///      "description": "When listed as a reference, the type (direction) of
    /// the reference.",
    ///      "type": "string",
    ///      "enum": [
    ///        "referral",
    ///        "referrer"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "references": {
    ///      "description": "A list of references to (referrer) or from
    /// (referral) this resource.",
    ///      "examples": [
    ///        [
    ///          {
    ///            "reference_type": "referrer",
    ///            "resource_id": "699d98642c564d2e855e9661899b7252",
    ///            "resource_name": "www.example.com",
    ///            "resource_type": "load_balancer"
    ///          },
    ///          {
    ///            "reference_type": "referral",
    ///            "resource_id": "f1aba936b94213e5b8dca0c0dbf1f9cc",
    ///            "resource_name": "Login page monitor",
    ///            "resource_type": "monitor"
    ///          }
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "description": "A reference to a load balancer resource.",
    ///        "type": "object"
    ///      }
    ///    },
    ///    "resource_id": {
    ///      "examples": [
    ///        "17b5962d775c646f3f9725cbc7a53df4"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "resource_name": {
    ///      "description": "The human-identifiable name of the resource.",
    ///      "examples": [
    ///        "primary-dc-1"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "resource_type": {
    ///      "description": "The type of the resource.",
    ///      "examples": [
    ///        "pool"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "load_balancer",
    ///        "monitor",
    ///        "pool"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingResourceReference {
        ///When listed as a reference, the type (direction) of the reference.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_type: ::std::option::Option<LoadBalancingResourceReferenceReferenceType>,
        ///A list of references to (referrer) or from (referral) this resource.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub references:
            ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_id: ::std::option::Option<::std::string::String>,
        ///The human-identifiable name of the resource.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_name: ::std::option::Option<::std::string::String>,
        ///The type of the resource.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resource_type: ::std::option::Option<LoadBalancingResourceReferenceResourceType>,
    }

    impl ::std::default::Default for LoadBalancingResourceReference {
        fn default() -> Self {
            Self {
                reference_type: Default::default(),
                references: Default::default(),
                resource_id: Default::default(),
                resource_name: Default::default(),
                resource_type: Default::default(),
            }
        }
    }

    impl LoadBalancingResourceReference {
        pub fn builder() -> crate::load::builder::LoadBalancingResourceReference {
            Default::default()
        }
    }

    ///`LoadBalancingResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "description": "Total number of results on the current page.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "description": "Current page within paginated list of results.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "description": "Total results available without any search
    /// parameters.",
    ///      "examples": [
    ///        2000
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_pages": {
    ///      "description": "Total number of pages available.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_pages: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for LoadBalancingResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
                total_pages: Default::default(),
            }
        }
    }

    impl LoadBalancingResultInfo {
        pub fn builder() -> crate::load::builder::LoadBalancingResultInfo {
            Default::default()
        }
    }

    ///The number of retries to attempt in case of a timeout before marking the
    /// origin as unhealthy. Retries are attempted immediately.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of retries to attempt in case of a timeout
    /// before marking the origin as unhealthy. Retries are attempted
    /// immediately.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingRetries(pub i64);

    impl ::std::ops::Deref for LoadBalancingRetries {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRetries> for i64 {
        fn from(value: LoadBalancingRetries) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingRetries {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingRetries {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingRetries {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///BETA Field Not General Access: A list of rules for this load balancer to
    /// execute.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "BETA Field Not General Access: A list of rules for this
    /// load balancer to execute.",
    ///  "type": "array",
    ///  "items": {
    ///    "description": "A rule object containing conditions and overrides for
    /// this load balancer to evaluate.",
    ///    "type": "object",
    ///    "properties": {
    ///      "condition": {
    ///        "description": "The condition expressions to evaluate. If the condition evaluates to true, the overrides or fixed_response in this rule will be applied. An empty condition is always true. For more details on condition expressions, please see https://developers.cloudflare.com/load-balancing/understand-basics/load-balancing-rules/expressions.",
    ///        "examples": [
    ///          "http.request.uri.path contains \"/testing\""
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "disabled": {
    ///        "description": "Disable this specific rule. It will no longer be
    /// evaluated by this load balancer.",
    ///        "type": "boolean",
    ///        "x-auditable": true
    ///      },
    ///      "fixed_response": {
    ///        "description": "A collection of fields used to directly respond
    /// to the eyeball instead of routing to a pool. If a fixed_response is
    /// supplied the rule will be marked as terminates.",
    ///        "type": "object",
    ///        "properties": {
    ///          "content_type": {
    ///            "description": "The http 'Content-Type' header to include in
    /// the response.",
    ///            "examples": [
    ///              "application/json"
    ///            ],
    ///            "type": "string",
    ///            "maxLength": 32,
    ///            "x-auditable": true
    ///          },
    ///          "location": {
    ///            "description": "The http 'Location' header to include in the
    /// response.",
    ///            "examples": [
    ///              "www.example.com"
    ///            ],
    ///            "type": "string",
    ///            "maxLength": 2048,
    ///            "x-auditable": true
    ///          },
    ///          "message_body": {
    ///            "description": "Text to include as the http body.",
    ///            "examples": [
    ///              "Testing Hello"
    ///            ],
    ///            "type": "string",
    ///            "maxLength": 1024,
    ///            "x-auditable": true
    ///          },
    ///          "status_code": {
    ///            "description": "The http status code to respond with.",
    ///            "type": "integer",
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      },
    ///      "name": {
    ///        "description": "Name of this rule. Only used for human
    /// readability.",
    ///        "examples": [
    ///          "route the path /testing to testing datacenter."
    ///        ],
    ///        "type": "string",
    ///        "maxLength": 200,
    ///        "x-auditable": true
    ///      },
    ///      "overrides": {
    ///        "description": "A collection of overrides to apply to the load balancer when this rule's condition is true. All fields are optional.",
    ///        "type": "object",
    ///        "properties": {
    ///          "adaptive_routing": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_adaptive_routing"
    ///          },
    ///          "country_pools": {
    ///            "$ref": "#/components/schemas/load-balancing_country_pools"
    ///          },
    ///          "default_pools": {
    ///            "$ref": "#/components/schemas/load-balancing_default_pools"
    ///          },
    ///          "fallback_pool": {
    ///            "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///          },
    ///          "location_strategy": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_location_strategy"
    ///          },
    ///          "pop_pools": {
    ///            "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///          },
    ///          "random_steering": {
    ///            "$ref": "#/components/schemas/load-balancing_random_steering"
    ///          },
    ///          "region_pools": {
    ///            "$ref": "#/components/schemas/load-balancing_region_pools"
    ///          },
    ///          "session_affinity": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_session_affinity"
    ///          },
    ///          "session_affinity_attributes": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///          },
    ///          "session_affinity_ttl": {
    ///            "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_ttl"
    ///          },
    ///          "steering_policy": {
    ///            "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///          },
    ///          "ttl": {
    ///            "$ref": "#/components/schemas/load-balancing_ttl"
    ///          }
    ///        }
    ///      },
    ///      "priority": {
    ///        "description": "The order in which rules should be executed in
    /// relation to each other. Lower values are executed first. Values do not
    /// need to be sequential. If no value is provided for any rule the array
    /// order of the rules field will be used to assign a priority.",
    ///        "type": "integer",
    ///        "minimum": 0.0,
    ///        "x-auditable": true
    ///      },
    ///      "terminates": {
    ///        "description": "If this rule's condition is true, this causes
    /// rule evaluation to stop after processing this rule.",
    ///        "type": "boolean",
    ///        "x-auditable": true
    ///      }
    ///    },
    ///    "additionalProperties": false
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingRules(pub ::std::vec::Vec<LoadBalancingRulesItem>);

    impl ::std::ops::Deref for LoadBalancingRules {
        type Target = ::std::vec::Vec<LoadBalancingRulesItem>;
        fn deref(&self) -> &::std::vec::Vec<LoadBalancingRulesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRules> for ::std::vec::Vec<LoadBalancingRulesItem> {
        fn from(value: LoadBalancingRules) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<LoadBalancingRulesItem>> for LoadBalancingRules {
        fn from(value: ::std::vec::Vec<LoadBalancingRulesItem>) -> Self {
            Self(value)
        }
    }

    ///A rule object containing conditions and overrides for this load balancer
    /// to evaluate.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A rule object containing conditions and overrides for
    /// this load balancer to evaluate.",
    ///  "type": "object",
    ///  "properties": {
    ///    "condition": {
    ///      "description": "The condition expressions to evaluate. If the condition evaluates to true, the overrides or fixed_response in this rule will be applied. An empty condition is always true. For more details on condition expressions, please see https://developers.cloudflare.com/load-balancing/understand-basics/load-balancing-rules/expressions.",
    ///      "examples": [
    ///        "http.request.uri.path contains \"/testing\""
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "disabled": {
    ///      "description": "Disable this specific rule. It will no longer be
    /// evaluated by this load balancer.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "fixed_response": {
    ///      "description": "A collection of fields used to directly respond to
    /// the eyeball instead of routing to a pool. If a fixed_response is
    /// supplied the rule will be marked as terminates.",
    ///      "type": "object",
    ///      "properties": {
    ///        "content_type": {
    ///          "description": "The http 'Content-Type' header to include in
    /// the response.",
    ///          "examples": [
    ///            "application/json"
    ///          ],
    ///          "type": "string",
    ///          "maxLength": 32,
    ///          "x-auditable": true
    ///        },
    ///        "location": {
    ///          "description": "The http 'Location' header to include in the
    /// response.",
    ///          "examples": [
    ///            "www.example.com"
    ///          ],
    ///          "type": "string",
    ///          "maxLength": 2048,
    ///          "x-auditable": true
    ///        },
    ///        "message_body": {
    ///          "description": "Text to include as the http body.",
    ///          "examples": [
    ///            "Testing Hello"
    ///          ],
    ///          "type": "string",
    ///          "maxLength": 1024,
    ///          "x-auditable": true
    ///        },
    ///        "status_code": {
    ///          "description": "The http status code to respond with.",
    ///          "type": "integer",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    "name": {
    ///      "description": "Name of this rule. Only used for human
    /// readability.",
    ///      "examples": [
    ///        "route the path /testing to testing datacenter."
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 200,
    ///      "x-auditable": true
    ///    },
    ///    "overrides": {
    ///      "description": "A collection of overrides to apply to the load balancer when this rule's condition is true. All fields are optional.",
    ///      "type": "object",
    ///      "properties": {
    ///        "adaptive_routing": {
    ///          "$ref": "#/components/schemas/load-balancing_adaptive_routing"
    ///        },
    ///        "country_pools": {
    ///          "$ref": "#/components/schemas/load-balancing_country_pools"
    ///        },
    ///        "default_pools": {
    ///          "$ref": "#/components/schemas/load-balancing_default_pools"
    ///        },
    ///        "fallback_pool": {
    ///          "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///        },
    ///        "location_strategy": {
    ///          "$ref": "#/components/schemas/load-balancing_location_strategy"
    ///        },
    ///        "pop_pools": {
    ///          "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///        },
    ///        "random_steering": {
    ///          "$ref": "#/components/schemas/load-balancing_random_steering"
    ///        },
    ///        "region_pools": {
    ///          "$ref": "#/components/schemas/load-balancing_region_pools"
    ///        },
    ///        "session_affinity": {
    ///          "$ref": "#/components/schemas/load-balancing_session_affinity"
    ///        },
    ///        "session_affinity_attributes": {
    ///          "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///        },
    ///        "session_affinity_ttl": {
    ///          "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_ttl"
    ///        },
    ///        "steering_policy": {
    ///          "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///        },
    ///        "ttl": {
    ///          "$ref": "#/components/schemas/load-balancing_ttl"
    ///        }
    ///      }
    ///    },
    ///    "priority": {
    ///      "description": "The order in which rules should be executed in
    /// relation to each other. Lower values are executed first. Values do not
    /// need to be sequential. If no value is provided for any rule the array
    /// order of the rules field will be used to assign a priority.",
    ///      "type": "integer",
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "terminates": {
    ///      "description": "If this rule's condition is true, this causes rule
    /// evaluation to stop after processing this rule.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct LoadBalancingRulesItem {
        ///The condition expressions to evaluate. If the condition evaluates to true, the overrides or fixed_response in this rule will be applied. An empty condition is always true. For more details on condition expressions, please see https://developers.cloudflare.com/load-balancing/understand-basics/load-balancing-rules/expressions.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub condition: ::std::option::Option<::std::string::String>,
        ///Disable this specific rule. It will no longer be evaluated by this
        /// load balancer.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fixed_response: ::std::option::Option<LoadBalancingRulesItemFixedResponse>,
        ///Name of this rule. Only used for human readability.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<LoadBalancingRulesItemName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub overrides: ::std::option::Option<LoadBalancingRulesItemOverrides>,
        ///The order in which rules should be executed in relation to each
        /// other. Lower values are executed first. Values do not need to be
        /// sequential. If no value is provided for any rule the array order of
        /// the rules field will be used to assign a priority.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<u64>,
        ///If this rule's condition is true, this causes rule evaluation to
        /// stop after processing this rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub terminates: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for LoadBalancingRulesItem {
        fn default() -> Self {
            Self {
                condition: Default::default(),
                disabled: Default::default(),
                fixed_response: Default::default(),
                name: Default::default(),
                overrides: Default::default(),
                priority: Default::default(),
                terminates: Default::default(),
            }
        }
    }

    impl LoadBalancingRulesItem {
        pub fn builder() -> crate::load::builder::LoadBalancingRulesItem {
            Default::default()
        }
    }

    ///A collection of fields used to directly respond to the eyeball instead
    /// of routing to a pool. If a fixed_response is supplied the rule will be
    /// marked as terminates.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A collection of fields used to directly respond to the
    /// eyeball instead of routing to a pool. If a fixed_response is supplied
    /// the rule will be marked as terminates.",
    ///  "type": "object",
    ///  "properties": {
    ///    "content_type": {
    ///      "description": "The http 'Content-Type' header to include in the
    /// response.",
    ///      "examples": [
    ///        "application/json"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 32,
    ///      "x-auditable": true
    ///    },
    ///    "location": {
    ///      "description": "The http 'Location' header to include in the
    /// response.",
    ///      "examples": [
    ///        "www.example.com"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 2048,
    ///      "x-auditable": true
    ///    },
    ///    "message_body": {
    ///      "description": "Text to include as the http body.",
    ///      "examples": [
    ///        "Testing Hello"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 1024,
    ///      "x-auditable": true
    ///    },
    ///    "status_code": {
    ///      "description": "The http status code to respond with.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingRulesItemFixedResponse {
        ///The http 'Content-Type' header to include in the response.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content_type: ::std::option::Option<LoadBalancingRulesItemFixedResponseContentType>,
        ///The http 'Location' header to include in the response.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub location: ::std::option::Option<LoadBalancingRulesItemFixedResponseLocation>,
        ///Text to include as the http body.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message_body: ::std::option::Option<LoadBalancingRulesItemFixedResponseMessageBody>,
        ///The http status code to respond with.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status_code: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for LoadBalancingRulesItemFixedResponse {
        fn default() -> Self {
            Self {
                content_type: Default::default(),
                location: Default::default(),
                message_body: Default::default(),
                status_code: Default::default(),
            }
        }
    }

    impl LoadBalancingRulesItemFixedResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingRulesItemFixedResponse {
            Default::default()
        }
    }

    ///The http 'Content-Type' header to include in the response.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The http 'Content-Type' header to include in the
    /// response.",
    ///  "examples": [
    ///    "application/json"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct LoadBalancingRulesItemFixedResponseContentType(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingRulesItemFixedResponseContentType {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRulesItemFixedResponseContentType>
        for ::std::string::String
    {
        fn from(value: LoadBalancingRulesItemFixedResponseContentType) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingRulesItemFixedResponseContentType {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingRulesItemFixedResponseContentType {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingRulesItemFixedResponseContentType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The http 'Location' header to include in the response.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The http 'Location' header to include in the
    /// response.",
    ///  "examples": [
    ///    "www.example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 2048,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct LoadBalancingRulesItemFixedResponseLocation(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingRulesItemFixedResponseLocation {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRulesItemFixedResponseLocation> for ::std::string::String {
        fn from(value: LoadBalancingRulesItemFixedResponseLocation) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingRulesItemFixedResponseLocation {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 2048usize {
                return Err("longer than 2048 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingRulesItemFixedResponseLocation {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingRulesItemFixedResponseLocation {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Text to include as the http body.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Text to include as the http body.",
    ///  "examples": [
    ///    "Testing Hello"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct LoadBalancingRulesItemFixedResponseMessageBody(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingRulesItemFixedResponseMessageBody {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRulesItemFixedResponseMessageBody>
        for ::std::string::String
    {
        fn from(value: LoadBalancingRulesItemFixedResponseMessageBody) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingRulesItemFixedResponseMessageBody {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingRulesItemFixedResponseMessageBody {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingRulesItemFixedResponseMessageBody {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Name of this rule. Only used for human readability.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Name of this rule. Only used for human readability.",
    ///  "examples": [
    ///    "route the path /testing to testing datacenter."
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 200,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct LoadBalancingRulesItemName(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingRulesItemName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingRulesItemName> for ::std::string::String {
        fn from(value: LoadBalancingRulesItemName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingRulesItemName {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 200usize {
                return Err("longer than 200 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingRulesItemName {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for LoadBalancingRulesItemName {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for LoadBalancingRulesItemName {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingRulesItemName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///A collection of overrides to apply to the load balancer when this rule's
    /// condition is true. All fields are optional.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A collection of overrides to apply to the load balancer
    /// when this rule's condition is true. All fields are optional.",
    ///  "type": "object",
    ///  "properties": {
    ///    "adaptive_routing": {
    ///      "$ref": "#/components/schemas/load-balancing_adaptive_routing"
    ///    },
    ///    "country_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_country_pools"
    ///    },
    ///    "default_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_default_pools"
    ///    },
    ///    "fallback_pool": {
    ///      "$ref": "#/components/schemas/load-balancing_fallback_pool"
    ///    },
    ///    "location_strategy": {
    ///      "$ref": "#/components/schemas/load-balancing_location_strategy"
    ///    },
    ///    "pop_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_pop_pools"
    ///    },
    ///    "random_steering": {
    ///      "$ref": "#/components/schemas/load-balancing_random_steering"
    ///    },
    ///    "region_pools": {
    ///      "$ref": "#/components/schemas/load-balancing_region_pools"
    ///    },
    ///    "session_affinity": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity"
    ///    },
    ///    "session_affinity_attributes": {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_session_affinity_attributes"
    ///    },
    ///    "session_affinity_ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_session_affinity_ttl"
    ///    },
    ///    "steering_policy": {
    ///      "$ref": "#/components/schemas/load-balancing_steering_policy"
    ///    },
    ///    "ttl": {
    ///      "$ref": "#/components/schemas/load-balancing_ttl"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingRulesItemOverrides {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub adaptive_routing: ::std::option::Option<LoadBalancingAdaptiveRouting>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub country_pools: ::std::option::Option<LoadBalancingCountryPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_pools: ::std::option::Option<LoadBalancingDefaultPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub fallback_pool: ::std::option::Option<LoadBalancingFallbackPool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub location_strategy: ::std::option::Option<LoadBalancingLocationStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pop_pools: ::std::option::Option<LoadBalancingPopPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub random_steering: ::std::option::Option<LoadBalancingRandomSteering>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub region_pools: ::std::option::Option<LoadBalancingRegionPools>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity: ::std::option::Option<LoadBalancingSessionAffinity>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_attributes:
            ::std::option::Option<LoadBalancingSessionAffinityAttributes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub session_affinity_ttl: ::std::option::Option<LoadBalancingSessionAffinityTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub steering_policy: ::std::option::Option<LoadBalancingSteeringPolicy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ttl: ::std::option::Option<LoadBalancingTtl>,
    }

    impl ::std::default::Default for LoadBalancingRulesItemOverrides {
        fn default() -> Self {
            Self {
                adaptive_routing: Default::default(),
                country_pools: Default::default(),
                default_pools: Default::default(),
                fallback_pool: Default::default(),
                location_strategy: Default::default(),
                pop_pools: Default::default(),
                random_steering: Default::default(),
                region_pools: Default::default(),
                session_affinity: Default::default(),
                session_affinity_attributes: Default::default(),
                session_affinity_ttl: Default::default(),
                steering_policy: Default::default(),
                ttl: Default::default(),
            }
        }
    }

    impl LoadBalancingRulesItemOverrides {
        pub fn builder() -> crate::load::builder::LoadBalancingRulesItemOverrides {
            Default::default()
        }
    }

    ///This field shows up only if the pool is disabled. This field is set with
    /// the time the pool was disabled at.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "This field shows up only if the pool is disabled. This
    /// field is set with the time the pool was disabled at.",
    ///  "readOnly": true,
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingSchemasDisabledAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for LoadBalancingSchemasDisabledAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingSchemasDisabledAt>
        for ::chrono::DateTime<::chrono::offset::Utc>
    {
        fn from(value: LoadBalancingSchemasDisabledAt) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingSchemasDisabledAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingSchemasDisabledAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingSchemasDisabledAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingSchemasDisabledAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether to enable (the default) this origin within the pool. Disabled
    /// origins will not receive traffic and are excluded from health checks.
    /// The origin will only be disabled for the current pool.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to enable (the default) this origin within the pool. Disabled origins will not receive traffic and are excluded from health checks. The origin will only be disabled for the current pool.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingSchemasEnabled(pub bool);

    impl ::std::ops::Deref for LoadBalancingSchemasEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingSchemasEnabled> for bool {
        fn from(value: LoadBalancingSchemasEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for LoadBalancingSchemasEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingSchemasEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingSchemasEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingSchemasEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingSchemasEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The request header is used to pass additional information with an HTTP
    /// request. Currently supported header is 'Host'.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The request header is used to pass additional
    /// information with an HTTP request. Currently supported header is
    /// 'Host'.",
    ///  "type": "object",
    ///  "properties": {
    ///    "Host": {
    ///      "$ref": "#/components/schemas/load-balancing_Host"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSchemasHeader {
        #[serde(
            rename = "Host",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub host: ::std::option::Option<LoadBalancingHost>,
    }

    impl ::std::default::Default for LoadBalancingSchemasHeader {
        fn default() -> Self {
            Self {
                host: Default::default(),
            }
        }
    }

    impl LoadBalancingSchemasHeader {
        pub fn builder() -> crate::load::builder::LoadBalancingSchemasHeader {
            Default::default()
        }
    }

    ///`LoadBalancingSchemasIdResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "id": {
    ///              "$ref":
    /// "#/components/schemas/load-balancing_schemas-identifier"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSchemasIdResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingSchemasIdResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingSchemasIdResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingSchemasIdResponse {
            Default::default()
        }
    }

    ///`LoadBalancingSchemasIdResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/load-balancing_schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSchemasIdResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<LoadBalancingSchemasIdentifier>,
    }

    impl ::std::default::Default for LoadBalancingSchemasIdResponseResult {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl LoadBalancingSchemasIdResponseResult {
        pub fn builder() -> crate::load::builder::LoadBalancingSchemasIdResponseResult {
            Default::default()
        }
    }

    ///`LoadBalancingSchemasResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/load-balancing_api-paginated-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/load-balancing_pool"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSchemasResponseCollection {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: ::std::vec::Vec<LoadBalancingPool>,
        pub result_info: LoadBalancingResultInfo,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingSchemasResponseCollection {
        pub fn builder() -> crate::load::builder::LoadBalancingSchemasResponseCollection {
            Default::default()
        }
    }

    ///`LoadBalancingSchemasSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/load-balancing_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/load-balancing_pool"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSchemasSingleResponse {
        pub errors: LoadBalancingMessages,
        pub messages: LoadBalancingMessages,
        pub result: LoadBalancingPool,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl LoadBalancingSchemasSingleResponse {
        pub fn builder() -> crate::load::builder::LoadBalancingSchemasSingleResponse {
            Default::default()
        }
    }

    ///`LoadBalancingSearch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "resources": {
    ///      "description": "A list of resources matching the search query.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/load-balancing_resource_reference"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSearch {
        ///A list of resources matching the search query.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub resources: ::std::vec::Vec<LoadBalancingResourceReference>,
    }

    impl ::std::default::Default for LoadBalancingSearch {
        fn default() -> Self {
            Self {
                resources: Default::default(),
            }
        }
    }

    impl LoadBalancingSearch {
        pub fn builder() -> crate::load::builder::LoadBalancingSearch {
            Default::default()
        }
    }

    ///`LoadBalancingSearchResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "result": {
    ///      "$ref": "#/components/schemas/load-balancing_search"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSearchResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<LoadBalancingSearch>,
    }

    impl ::std::default::Default for LoadBalancingSearchResult {
        fn default() -> Self {
            Self {
                result: Default::default(),
            }
        }
    }

    impl LoadBalancingSearchResult {
        pub fn builder() -> crate::load::builder::LoadBalancingSearchResult {
            Default::default()
        }
    }

    ///Configures attributes for session affinity.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configures attributes for session affinity.",
    ///  "type": "object",
    ///  "properties": {
    ///    "drain_duration": {
    ///      "description": "Configures the drain duration in seconds. This
    /// field is only used when session affinity is enabled on the load
    /// balancer.",
    ///      "examples": [
    ///        100
    ///      ],
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "headers": {
    ///      "description": "Configures the names of HTTP headers to base
    /// session affinity on when header `session_affinity` is enabled. At least
    /// one HTTP header name must be provided. To specify the exact cookies to
    /// be used, include an item in the following format:
    /// `\"cookie:<cookie-name-1>,<cookie-name-2>\"` (example) where everything
    /// after the colon is a comma-separated list of cookie names. Providing
    /// only `\"cookie\"` will result in all cookies being used. The default max
    /// number of HTTP header names that can be provided depends on your plan: 5
    /// for Enterprise, 1 for all other plans.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "An HTTP header name.",
    ///        "type": "string",
    ///        "maxLength": 100,
    ///        "minLength": 1,
    ///        "pattern": "^[a-zA-Z0-9_-]+$",
    ///        "x-auditable": true
    ///      },
    ///      "uniqueItems": true
    ///    },
    ///    "require_all_headers": {
    ///      "description": "When header `session_affinity` is enabled, this
    /// option can be used to specify how HTTP headers on load balancing
    /// requests will be used. The supported values are: - `\"true\"`: Load
    /// balancing requests must contain *all* of the HTTP headers specified by
    /// the `headers` session affinity attribute, otherwise sessions aren't
    /// created. - `\"false\"`: Load balancing requests must contain *at least
    /// one* of the HTTP headers specified by the `headers` session affinity
    /// attribute, otherwise sessions aren't created.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "samesite": {
    ///      "description": "Configures the SameSite attribute on session
    /// affinity cookie. Value \"Auto\" will be translated to \"Lax\" or
    /// \"None\" depending if Always Use HTTPS is enabled. Note: when using
    /// value \"None\", the secure attribute can not be set to \"Never\".",
    ///      "examples": [
    ///        "Auto"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "Auto",
    ///        "Lax",
    ///        "None",
    ///        "Strict"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "secure": {
    ///      "description": "Configures the Secure attribute on session affinity
    /// cookie. Value \"Always\" indicates the Secure attribute will be set in
    /// the Set-Cookie header, \"Never\" indicates the Secure attribute will not
    /// be set, and \"Auto\" will set the Secure attribute depending if Always
    /// Use HTTPS is enabled.",
    ///      "examples": [
    ///        "Auto"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "Auto",
    ///        "Always",
    ///        "Never"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "zero_downtime_failover": {
    ///      "description": "Configures the zero-downtime failover between
    /// origins within a pool when session affinity is enabled. This feature is
    /// currently incompatible with Argo, Tiered Cache, and Bandwidth Alliance.
    /// The supported values are: - `\"none\"`: No failover takes place for
    /// sessions pinned to the origin (default). - `\"temporary\"`: Traffic will
    /// be sent to another other healthy origin until the originally pinned
    /// origin is available; note that this can potentially result in heavy
    /// origin flapping. - `\"sticky\"`: The session affinity cookie is updated
    /// and subsequent requests are sent to the new origin. Note: Zero-downtime
    /// failover with sticky sessions is currently not supported for session
    /// affinity by header.",
    ///      "examples": [
    ///        "sticky"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "none",
    ///        "temporary",
    ///        "sticky"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct LoadBalancingSessionAffinityAttributes {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub drain_duration: ::std::option::Option<f64>,
        ///Configures the names of HTTP headers to base session affinity on
        /// when header `session_affinity` is enabled. At least one HTTP header
        /// name must be provided. To specify the exact cookies to be used,
        /// include an item in the following format:
        /// `"cookie:<cookie-name-1>,<cookie-name-2>"` (example) where
        /// everything after the colon is a comma-separated list of cookie
        /// names. Providing only `"cookie"` will result in all cookies being
        /// used. The default max number of HTTP header names that can be
        /// provided depends on your plan: 5 for Enterprise, 1 for all other
        /// plans.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub headers: ::std::option::Option<Vec<LoadBalancingSessionAffinityAttributesHeadersItem>>,
        ///When header `session_affinity` is enabled, this option can be used
        /// to specify how HTTP headers on load balancing requests will be used.
        /// The supported values are: - `"true"`: Load balancing requests must
        /// contain *all* of the HTTP headers specified by the `headers` session
        /// affinity attribute, otherwise sessions aren't created. - `"false"`:
        /// Load balancing requests must contain *at least one* of the HTTP
        /// headers specified by the `headers` session affinity attribute,
        /// otherwise sessions aren't created.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub require_all_headers: ::std::option::Option<bool>,
        ///Configures the SameSite attribute on session affinity cookie. Value
        /// "Auto" will be translated to "Lax" or "None" depending if Always Use
        /// HTTPS is enabled. Note: when using value "None", the secure
        /// attribute can not be set to "Never".
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub samesite: ::std::option::Option<LoadBalancingSessionAffinityAttributesSamesite>,
        ///Configures the Secure attribute on session affinity cookie. Value
        /// "Always" indicates the Secure attribute will be set in the
        /// Set-Cookie header, "Never" indicates the Secure attribute will not
        /// be set, and "Auto" will set the Secure attribute depending if Always
        /// Use HTTPS is enabled.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secure: ::std::option::Option<LoadBalancingSessionAffinityAttributesSecure>,
        ///Configures the zero-downtime failover between origins within a pool
        /// when session affinity is enabled. This feature is currently
        /// incompatible with Argo, Tiered Cache, and Bandwidth Alliance. The
        /// supported values are: - `"none"`: No failover takes place for
        /// sessions pinned to the origin (default). - `"temporary"`: Traffic
        /// will be sent to another other healthy origin until the originally
        /// pinned origin is available; note that this can potentially result in
        /// heavy origin flapping. - `"sticky"`: The session affinity cookie is
        /// updated and subsequent requests are sent to the new origin. Note:
        /// Zero-downtime failover with sticky sessions is currently not
        /// supported for session affinity by header.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zero_downtime_failover:
            ::std::option::Option<LoadBalancingSessionAffinityAttributesZeroDowntimeFailover>,
    }

    impl ::std::default::Default for LoadBalancingSessionAffinityAttributes {
        fn default() -> Self {
            Self {
                drain_duration: Default::default(),
                headers: Default::default(),
                require_all_headers: Default::default(),
                samesite: Default::default(),
                secure: Default::default(),
                zero_downtime_failover: Default::default(),
            }
        }
    }

    impl LoadBalancingSessionAffinityAttributes {
        pub fn builder() -> crate::load::builder::LoadBalancingSessionAffinityAttributes {
            Default::default()
        }
    }

    ///An HTTP header name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An HTTP header name.",
    ///  "type": "string",
    ///  "maxLength": 100,
    ///  "minLength": 1,
    ///  "pattern": "^[a-zA-Z0-9_-]+$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct LoadBalancingSessionAffinityAttributesHeadersItem(::std::string::String);

    impl ::std::ops::Deref for LoadBalancingSessionAffinityAttributesHeadersItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingSessionAffinityAttributesHeadersItem>
        for ::std::string::String
    {
        fn from(value: LoadBalancingSessionAffinityAttributesHeadersItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for LoadBalancingSessionAffinityAttributesHeadersItem {
        type Err = crate::load::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-zA-Z0-9_-]+$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-zA-Z0-9_-]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingSessionAffinityAttributesHeadersItem {
        type Error = crate::load::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::load::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for LoadBalancingSessionAffinityAttributesHeadersItem {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::load::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`LoadBalancingSessionAffinityTtl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Time, in seconds, until a client's session expires
    /// after being created. Once the expiry time has been reached, subsequent
    /// requests may get sent to a different origin server. The accepted ranges
    /// per `session_affinity` policy are: - `\"cookie\"` / `\"ip_cookie\"`: The
    /// current default of 23 hours will be used unless explicitly set. The
    /// accepted range of values is between [1800, 604800]. - `\"header\"`: The
    /// current default of 1800 seconds will be used unless explicitly set. The
    /// accepted range of values is between [30, 3600]. Note: With session
    /// affinity by header, sessions only expire after they haven't been used
    /// for the number of seconds specified.",
    ///  "examples": [
    ///    1800
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingSessionAffinityTtl(pub f64);

    impl ::std::ops::Deref for LoadBalancingSessionAffinityTtl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingSessionAffinityTtl> for f64 {
        fn from(value: LoadBalancingSessionAffinityTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for LoadBalancingSessionAffinityTtl {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingSessionAffinityTtl {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingSessionAffinityTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingSessionAffinityTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingSessionAffinityTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The timeout (in seconds) before marking the health check as failed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timeout (in seconds) before marking the health
    /// check as failed.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingTimeout(pub i64);

    impl ::std::ops::Deref for LoadBalancingTimeout {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingTimeout> for i64 {
        fn from(value: LoadBalancingTimeout) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for LoadBalancingTimeout {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingTimeout {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingTimeout {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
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
    pub struct LoadBalancingTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for LoadBalancingTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: LoadBalancingTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for LoadBalancingTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingTtl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Time to live (TTL) of the DNS entry for the IP address
    /// returned by this load balancer. This only applies to gray-clouded
    /// (unproxied) load balancers.",
    ///  "examples": [
    ///    30
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingTtl(pub f64);

    impl ::std::ops::Deref for LoadBalancingTtl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingTtl> for f64 {
        fn from(value: LoadBalancingTtl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for LoadBalancingTtl {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingTtl {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingTtl {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingTtl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///End date and time of requesting data period in the ISO8601 format.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "End date and time of requesting data period in the
    /// ISO8601 format.",
    ///  "examples": [
    ///    "2016-11-11T13:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingUntil(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for LoadBalancingUntil {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingUntil> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: LoadBalancingUntil) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for LoadBalancingUntil {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingUntil {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingUntil {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingUntil {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingUntil {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`LoadBalancingWeight`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The weight of this origin relative to other origins in
    /// the pool. Based on the configured weight the total traffic is
    /// distributed among origins within the pool.\n-
    /// `origin_steering.policy=\"least_outstanding_requests\"`: Use weight to
    /// scale the origin's outstanding requests.\n-
    /// `origin_steering.policy=\"least_connections\"`: Use weight to scale the
    /// origin's open connections.",
    ///  "examples": [
    ///    0.6
    ///  ],
    ///  "type": "number",
    ///  "multipleOf": 0.01,
    ///  "maximum": 1.0,
    ///  "minimum": 0.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct LoadBalancingWeight(pub f64);

    impl ::std::ops::Deref for LoadBalancingWeight {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<LoadBalancingWeight> for f64 {
        fn from(value: LoadBalancingWeight) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for LoadBalancingWeight {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for LoadBalancingWeight {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for LoadBalancingWeight {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for LoadBalancingWeight {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for LoadBalancingWeight {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
