use crate::diagnostics::types::*;

    ///`DiagnosticsTracerouteBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "targets"
    ///  ],
    ///  "properties": {
    ///    "colos": {
    ///      "$ref": "#/components/schemas/magic-transit_colos"
    ///    },
    ///    "options": {
    ///      "$ref": "#/components/schemas/magic-transit_options"
    ///    },
    ///    "targets": {
    ///      "$ref": "#/components/schemas/magic-transit_targets"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DiagnosticsTracerouteBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub colos: ::std::option::Option<MagicTransitColos>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub options: ::std::option::Option<MagicTransitOptions>,
        pub targets: MagicTransitTargets,
    }

    impl DiagnosticsTracerouteBody {
        pub fn builder() -> crate::diagnostics::builder::DiagnosticsTracerouteBody {
            Default::default()
        }
    }
