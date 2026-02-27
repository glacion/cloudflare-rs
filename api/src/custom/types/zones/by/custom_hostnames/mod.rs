use crate::custom::types::*;

    ///Fully qualified domain name to match against. This parameter cannot be
    /// used with the 'id' parameter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Fully qualified domain name to match against. This
    /// parameter cannot be used with the 'id' parameter.",
    ///  "examples": [
    ///    "app.example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 255
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CustomHostnameForAZoneListCustomHostnamesHostname(::std::string::String);

    impl ::std::ops::Deref for CustomHostnameForAZoneListCustomHostnamesHostname {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CustomHostnameForAZoneListCustomHostnamesHostname>
        for ::std::string::String
    {
        fn from(value: CustomHostnameForAZoneListCustomHostnamesHostname) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CustomHostnameForAZoneListCustomHostnamesHostname {
        type Err = crate::custom::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            if value.chars().count() > 255usize {
                return Err("longer than 255 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomHostnameForAZoneListCustomHostnamesHostname {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CustomHostnameForAZoneListCustomHostnamesHostname {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::custom::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Hostname ID to match against. This ID was generated and returned during
    /// the initial custom_hostname creation. This parameter cannot be used with
    /// the 'hostname' parameter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Hostname ID to match against. This ID was generated and
    /// returned during the initial custom_hostname creation. This parameter
    /// cannot be used with the 'hostname' parameter.",
    ///  "examples": [
    ///    "0d89c70d-ad9f-4843-b99f-6cc0252067e9"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36,
    ///  "minLength": 36
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CustomHostnameForAZoneListCustomHostnamesId(::std::string::String);

    impl ::std::ops::Deref for CustomHostnameForAZoneListCustomHostnamesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CustomHostnameForAZoneListCustomHostnamesId> for ::std::string::String {
        fn from(value: CustomHostnameForAZoneListCustomHostnamesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CustomHostnameForAZoneListCustomHostnamesId {
        type Err = crate::custom::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            if value.chars().count() < 36usize {
                return Err("shorter than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CustomHostnameForAZoneListCustomHostnamesId {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CustomHostnameForAZoneListCustomHostnamesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::custom::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CustomHostnameForAZoneListCustomHostnamesSsl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to filter hostnames based on if they have SSL
    /// enabled.",
    ///  "enum": [
    ///    0,
    ///    1
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CustomHostnameForAZoneListCustomHostnamesSsl(f64);

    impl ::std::ops::Deref for CustomHostnameForAZoneListCustomHostnamesSsl {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<CustomHostnameForAZoneListCustomHostnamesSsl> for f64 {
        fn from(value: CustomHostnameForAZoneListCustomHostnamesSsl) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for CustomHostnameForAZoneListCustomHostnamesSsl {
        type Error = crate::custom::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::custom::types::error::ConversionError> {
            if ![0_f64, 1_f64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CustomHostnameForAZoneListCustomHostnamesSsl {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }
