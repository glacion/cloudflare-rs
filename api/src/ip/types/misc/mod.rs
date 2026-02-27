use crate::ip::types::*;

    ///`IpAccessRulesForAUserCreateAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "configuration",
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_notes"
    ///        },
    ///        {}
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAUserCreateAnIpAccessRuleBody {
        pub configuration: FirewallConfiguration,
        pub mode: FirewallSchemasMode,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl IpAccessRulesForAUserCreateAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAUserCreateAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAccessRulesForAUserUpdateAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "$ref": "#/components/schemas/firewall_notes"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAUserUpdateAnIpAccessRuleBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<FirewallSchemasMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl ::std::default::Default for IpAccessRulesForAUserUpdateAnIpAccessRuleBody {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                notes: Default::default(),
            }
        }
    }

    impl IpAccessRulesForAUserUpdateAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAUserUpdateAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAccessRulesForAZoneCreateAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "configuration",
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_notes"
    ///        },
    ///        {}
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAZoneCreateAnIpAccessRuleBody {
        pub configuration: FirewallConfiguration,
        pub mode: FirewallSchemasMode,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl IpAccessRulesForAZoneCreateAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAZoneCreateAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAccessRulesForAZoneDeleteAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "cascade": {
    ///      "description": "The level to attempt to delete similar rules
    /// defined for other zones with the same owner. The default value is
    /// `none`, which will only delete the current rule. Using `basic` will
    /// delete rules that match the same action (mode) and configuration, while
    /// using `aggressive` will delete rules that match the same
    /// configuration.",
    ///      "type": "string",
    ///      "enum": [
    ///        "none",
    ///        "basic",
    ///        "aggressive"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAZoneDeleteAnIpAccessRuleBody {
        ///The level to attempt to delete similar rules defined for other zones
        /// with the same owner. The default value is `none`, which will only
        /// delete the current rule. Using `basic` will delete rules that match
        /// the same action (mode) and configuration, while using `aggressive`
        /// will delete rules that match the same configuration.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cascade: ::std::option::Option<IpAccessRulesForAZoneDeleteAnIpAccessRuleBodyCascade>,
    }

    impl ::std::default::Default for IpAccessRulesForAZoneDeleteAnIpAccessRuleBody {
        fn default() -> Self {
            Self {
                cascade: Default::default(),
            }
        }
    }

    impl IpAccessRulesForAZoneDeleteAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAZoneDeleteAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAccessRulesForAZoneUpdateAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "$ref": "#/components/schemas/firewall_notes"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAZoneUpdateAnIpAccessRuleBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<FirewallSchemasMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl ::std::default::Default for IpAccessRulesForAZoneUpdateAnIpAccessRuleBody {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                notes: Default::default(),
            }
        }
    }

    impl IpAccessRulesForAZoneUpdateAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAZoneUpdateAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAccessRulesForAnAccountCreateAnIpAccessRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "configuration",
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_notes"
    ///        },
    ///        {}
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAccessRulesForAnAccountCreateAnIpAccessRuleBody {
        pub configuration: FirewallConfiguration,
        pub mode: FirewallSchemasMode,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl IpAccessRulesForAnAccountCreateAnIpAccessRuleBody {
        pub fn builder() -> crate::ip::builder::IpAccessRulesForAnAccountCreateAnIpAccessRuleBody {
            Default::default()
        }
    }

    ///`IpAddressManagementAddressMapsCreateAddressMapBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/addressing_schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/addressing_enabled"
    ///    },
    ///    "ips": {
    ///      "examples": [
    ///        [
    ///          "192.0.2.1"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/addressing_ip_address"
    ///      }
    ///    },
    ///    "memberships": {
    ///      "$ref": "#/components/schemas/addressing_membership_requests"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementAddressMapsCreateAddressMapBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<AddressingSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<AddressingEnabled>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub ips: ::std::vec::Vec<AddressingIpAddress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub memberships: ::std::option::Option<AddressingMembershipRequests>,
    }

    impl ::std::default::Default for IpAddressManagementAddressMapsCreateAddressMapBody {
        fn default() -> Self {
            Self {
                description: Default::default(),
                enabled: Default::default(),
                ips: Default::default(),
                memberships: Default::default(),
            }
        }
    }

    impl IpAddressManagementAddressMapsCreateAddressMapBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementAddressMapsCreateAddressMapBody {
            Default::default()
        }
    }

    ///`IpAddressManagementAddressMapsUpdateAddressMapBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "default_sni": {
    ///      "$ref": "#/components/schemas/addressing_default_sni"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/addressing_schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/addressing_enabled"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementAddressMapsUpdateAddressMapBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_sni: ::std::option::Option<AddressingDefaultSni>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<AddressingSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<AddressingEnabled>,
    }

    impl ::std::default::Default for IpAddressManagementAddressMapsUpdateAddressMapBody {
        fn default() -> Self {
            Self {
                default_sni: Default::default(),
                description: Default::default(),
                enabled: Default::default(),
            }
        }
    }

    impl IpAddressManagementAddressMapsUpdateAddressMapBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementAddressMapsUpdateAddressMapBody {
            Default::default()
        }
    }

    ///`IpAddressManagementDynamicAdvertisementUpdatePrefixDynamicAdvertisementStatusBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "advertised"
    ///  ],
    ///  "properties": {
    ///    "advertised": {
    ///      "$ref":
    /// "#/components/schemas/addressing_components-schemas-advertised"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementDynamicAdvertisementUpdatePrefixDynamicAdvertisementStatusBody {
        pub advertised: AddressingComponentsSchemasAdvertised,
    }

    impl IpAddressManagementDynamicAdvertisementUpdatePrefixDynamicAdvertisementStatusBody {
        pub fn builder () -> builder :: IpAddressManagementDynamicAdvertisementUpdatePrefixDynamicAdvertisementStatusBody{
            Default::default()
        }
    }

    ///`IpAddressManagementPrefixDelegationCreatePrefixDelegationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "cidr",
    ///    "delegated_account_id"
    ///  ],
    ///  "properties": {
    ///    "cidr": {
    ///      "$ref": "#/components/schemas/addressing_cidr"
    ///    },
    ///    "delegated_account_id": {
    ///      "$ref":
    /// "#/components/schemas/addressing_delegated_account_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementPrefixDelegationCreatePrefixDelegationBody {
        pub cidr: AddressingCidr,
        pub delegated_account_id: AddressingDelegatedAccountIdentifier,
    }

    impl IpAddressManagementPrefixDelegationCreatePrefixDelegationBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementPrefixDelegationCreatePrefixDelegationBody {
            Default::default()
        }
    }

    ///`IpAddressManagementPrefixesAddPrefixBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "asn",
    ///    "cidr"
    ///  ],
    ///  "properties": {
    ///    "asn": {
    ///      "$ref": "#/components/schemas/addressing_asn"
    ///    },
    ///    "cidr": {
    ///      "$ref": "#/components/schemas/addressing_cidr"
    ///    },
    ///    "delegate_loa_creation": {
    ///      "$ref": "#/components/schemas/addressing_delegate_loa_creation"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/addressing_description"
    ///    },
    ///    "loa_document_id": {
    ///      "$ref": "#/components/schemas/addressing_loa_document_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementPrefixesAddPrefixBody {
        pub asn: AddressingAsn,
        pub cidr: AddressingCidr,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delegate_loa_creation: ::std::option::Option<AddressingDelegateLoaCreation>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<AddressingDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub loa_document_id: ::std::option::Option<AddressingLoaDocumentIdentifier>,
    }

    impl IpAddressManagementPrefixesAddPrefixBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementPrefixesAddPrefixBody {
            Default::default()
        }
    }

    ///`IpAddressManagementPrefixesUpdatePrefixDescriptionBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "required": [
    ///    "description"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/addressing_description"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementPrefixesUpdatePrefixDescriptionBody {
        pub description: AddressingDescription,
    }

    impl IpAddressManagementPrefixesUpdatePrefixDescriptionBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementPrefixesUpdatePrefixDescriptionBody {
            Default::default()
        }
    }

    ///`IpAddressManagementPrefixesUploadLoaDocumentBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "loa_document"
    ///  ],
    ///  "properties": {
    ///    "loa_document": {
    ///      "description": "LOA document to upload.",
    ///      "examples": [
    ///        "@document.pdf"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct IpAddressManagementPrefixesUploadLoaDocumentBody {
        ///LOA document to upload.
        pub loa_document: ::std::string::String,
    }

    impl IpAddressManagementPrefixesUploadLoaDocumentBody {
        pub fn builder() -> crate::ip::builder::IpAddressManagementPrefixesUploadLoaDocumentBody {
            Default::default()
        }
    }
