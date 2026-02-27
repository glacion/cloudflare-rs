use crate::load::types::*;

    ///`LoadBalancersCreateLoadBalancerBody`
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
    pub struct LoadBalancersCreateLoadBalancerBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub adaptive_routing: ::std::option::Option<LoadBalancingAdaptiveRouting>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub country_pools: ::std::option::Option<LoadBalancingCountryPools>,
        pub default_pools: LoadBalancingDefaultPools,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<LoadBalancingComponentsSchemasDescription>,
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

    impl LoadBalancersCreateLoadBalancerBody {
        pub fn builder() -> crate::load::builder::LoadBalancersCreateLoadBalancerBody {
            Default::default()
        }
    }
