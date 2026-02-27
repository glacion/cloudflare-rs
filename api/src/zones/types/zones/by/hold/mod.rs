use crate::zones::types::*;

        #[derive(Clone, Debug)]
        pub struct Zones0HoldPatchBody {
            hold_after: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            include_subdomains:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for Zones0HoldPatchBody {
            fn default() -> Self {
                Self {
                    hold_after: Ok(Default::default()),
                    include_subdomains: Ok(Default::default()),
                }
            }
        }

        impl Zones0HoldPatchBody {
            pub fn hold_after<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.hold_after = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hold_after: {e}"));
                self
            }
            pub fn include_subdomains<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_subdomains = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_subdomains: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<Zones0HoldPatchBody> for super::Zones0HoldPatchBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Zones0HoldPatchBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    hold_after: value.hold_after?,
                    include_subdomains: value.include_subdomains?,
                })
            }
        }

        impl ::std::convert::From<super::Zones0HoldPatchBody> for Zones0HoldPatchBody {
            fn from(value: super::Zones0HoldPatchBody) -> Self {
                Self {
                    hold_after: Ok(value.hold_after),
                    include_subdomains: Ok(value.include_subdomains),
                }
            }
        }

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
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
    pub struct ZonesSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for ZonesSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSchemasIdentifier> for ::std::string::String {
        fn from(value: ZonesSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesSchemasIdentifier {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zones::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
