use crate::cloudflare::types::*;

    ///`CloudflareTunnelCreateACloudflareTunnelBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "config_src": {
    ///      "$ref": "#/components/schemas/tunnel_config_src"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_name"
    ///    },
    ///    "tunnel_secret": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_secret"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelCreateACloudflareTunnelBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub config_src: ::std::option::Option<TunnelConfigSrc>,
        pub name: TunnelTunnelName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tunnel_secret: ::std::option::Option<TunnelTunnelSecret>,
    }

    impl CloudflareTunnelCreateACloudflareTunnelBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelCreateACloudflareTunnelBody {
            Default::default()
        }
    }
