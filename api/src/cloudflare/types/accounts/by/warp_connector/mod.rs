use crate::cloudflare::types::*;

    ///`CloudflareTunnelCreateAWarpConnectorTunnelBody`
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
    ///    "name": {
    ///      "$ref": "#/components/schemas/tunnel_tunnel_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CloudflareTunnelCreateAWarpConnectorTunnelBody {
        pub name: TunnelTunnelName,
    }

    impl CloudflareTunnelCreateAWarpConnectorTunnelBody {
        pub fn builder() -> crate::cloudflare::builder::CloudflareTunnelCreateAWarpConnectorTunnelBody {
            Default::default()
        }
    }
