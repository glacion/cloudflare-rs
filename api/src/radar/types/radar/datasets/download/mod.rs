use crate::radar::types::*;

        #[derive(Clone, Debug)]
        pub struct RadarPostReportsDatasetDownloadUrlBody {
            dataset_id: ::std::result::Result<i64, ::std::string::String>,
        }

        impl ::std::default::Default for RadarPostReportsDatasetDownloadUrlBody {
            fn default() -> Self {
                Self {
                    dataset_id: Err("no value supplied for dataset_id".to_string()),
                }
            }
        }

        impl RadarPostReportsDatasetDownloadUrlBody {
            pub fn dataset_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.dataset_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dataset_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RadarPostReportsDatasetDownloadUrlBody>
            for super::RadarPostReportsDatasetDownloadUrlBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RadarPostReportsDatasetDownloadUrlBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dataset_id: value.dataset_id?,
                })
            }
        }

        impl ::std::convert::From<super::RadarPostReportsDatasetDownloadUrlBody>
            for RadarPostReportsDatasetDownloadUrlBody
        {
            fn from(value: super::RadarPostReportsDatasetDownloadUrlBody) -> Self {
                Self {
                    dataset_id: Ok(value.dataset_id),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum RadarPostReportsDatasetDownloadUrlFormat {
        #[serde(rename = "JSON")]
        Json,
        #[serde(rename = "CSV")]
        Csv,
    }

    impl ::std::fmt::Display for RadarPostReportsDatasetDownloadUrlFormat {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Json => f.write_str("JSON"),
                Self::Csv => f.write_str("CSV"),
            }
        }
    }

    impl ::std::str::FromStr for RadarPostReportsDatasetDownloadUrlFormat {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            match value {
                "JSON" => Ok(Self::Json),
                "CSV" => Ok(Self::Csv),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarPostReportsDatasetDownloadUrlFormat {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarPostReportsDatasetDownloadUrlFormat {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarPostReportsDatasetDownloadUrlFormat {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }
