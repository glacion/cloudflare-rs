use crate::spectrum::types::*;

    ///`SpectrumConfigZoneIdentifier`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "Zone identifier."
    ///    },
    ///    {
    ///      "readOnly": true
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/spectrum-config_identifier"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpectrumConfigZoneIdentifier(pub SpectrumConfigIdentifier);

    impl ::std::ops::Deref for SpectrumConfigZoneIdentifier {
        type Target = SpectrumConfigIdentifier;
        fn deref(&self) -> &SpectrumConfigIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<SpectrumConfigZoneIdentifier> for SpectrumConfigIdentifier {
        fn from(value: SpectrumConfigZoneIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<SpectrumConfigIdentifier> for SpectrumConfigZoneIdentifier {
        fn from(value: SpectrumConfigIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SpectrumConfigZoneIdentifier {
        type Err = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpectrumConfigZoneIdentifier {
        type Error = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SpectrumConfigZoneIdentifier {
        type Error = <SpectrumConfigIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SpectrumConfigZoneIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
