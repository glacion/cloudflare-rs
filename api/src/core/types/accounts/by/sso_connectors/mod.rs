use crate::core::types::*;

    ///Account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Account Identifier",
    ///  "description": "Account identifier tag.",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/iam_common_components-schemas-identifier"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct IamAccountIdentifier(pub IamCommonComponentsSchemasIdentifier);

    impl ::std::ops::Deref for IamAccountIdentifier {
        type Target = IamCommonComponentsSchemasIdentifier;
        fn deref(&self) -> &IamCommonComponentsSchemasIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<IamAccountIdentifier> for IamCommonComponentsSchemasIdentifier {
        fn from(value: IamAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<IamCommonComponentsSchemasIdentifier> for IamAccountIdentifier {
        fn from(value: IamCommonComponentsSchemasIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for IamAccountIdentifier {
        type Err = <IamCommonComponentsSchemasIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for IamAccountIdentifier {
        type Error = <IamCommonComponentsSchemasIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for IamAccountIdentifier {
        type Error = <IamCommonComponentsSchemasIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for IamAccountIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
