use std::fmt::Display;

use crate::DataType;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum ImuType {
    /// Accelerometer data
    Accelerometer,
    AccelerometerMagnitude,
    /// Gyroscope data
    Gyroscope,
    GyroscopeMagnitude,
    /// GoPro only. Normalized vector pointing
    /// towards earth's centre of gravity.
    /// automatically derived from accelerometer
    /// and gyroscope data done by the device.
    Gravity,
    GravityMagnitude,
    #[default]
    None
}

impl Display for ImuType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Accelerometer => write!(f, "Accelerometer"),
            Self::AccelerometerMagnitude => write!(f, "Accelerometer, magnitude"),
            Self::Gyroscope => write!(f, "Gyroscope"),
            Self::GyroscopeMagnitude => write!(f, "Gyroscope, magnitude"),
            Self::Gravity => write!(f, "Gravity vector"),
            Self::GravityMagnitude => write!(f, "Gravity vector, magnitude"),
            Self::None => write!(f, "Unknown"),
        }
    }
}

// impl From<&crate::DataType> for Vec<ImuType> {
//     fn from(value: &crate::DataType) -> Self {
//         match value {
//             DataType::Accelerometer => vec![ImuType::Accelerometer],
//             DataType::Gyroscope => vec![ImuType::Gyroscope],
//             DataType::Gravity => vec![ImuType::Gravity],
//             DataType::Imu => vec![ImuType::Accelerometer, ImuType::Gyroscope, ImuType::Gravity],
//             _ => vec![],
//         }
//     }
// }

impl From<&crate::DataType> for ImuType {
    fn from(value: &crate::DataType) -> Self {
        match value {
            DataType::Accelerometer => Self::Accelerometer,
            DataType::AccelerometerMagnitude => Self::AccelerometerMagnitude,
            DataType::Gyroscope => Self::Gyroscope,
            DataType::GyroscopeMagnitude => Self::GyroscopeMagnitude,
            DataType::Gravity => Self::Gravity,
            DataType::GravityMagnitude => Self::GravityMagnitude,
            _ => Self::None,
        }
    }
}

impl From<&str> for ImuType {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "acc" | "accelerometer" => Self::Accelerometer,
            "grv" | "gravityvector" => Self::Gravity,
            "gyr" | "gyro" | "gyroscope" => Self::Gyroscope,
            _ => Self::None,
        }
    }
}

impl From<gpmf_rs::ImuType> for ImuType {
    fn from(value: gpmf_rs::ImuType) -> Self {
        match value {
            gpmf_rs::ImuType::Accelerometer => Self::Accelerometer,
            gpmf_rs::ImuType::GravityVector => Self::Gravity,
            gpmf_rs::ImuType::Gyroscope => Self::Gyroscope,
            gpmf_rs::ImuType::Unknown => Self::None,
        }
    }
}

impl Into<gpmf_rs::ImuType> for ImuType {
    fn into(self) -> gpmf_rs::ImuType {
        match self {
            Self::Accelerometer => gpmf_rs::ImuType::Accelerometer,
            Self::AccelerometerMagnitude => gpmf_rs::ImuType::Accelerometer,
            Self::Gravity => gpmf_rs::ImuType::GravityVector,
            Self::GravityMagnitude => gpmf_rs::ImuType::GravityVector,
            Self::Gyroscope => gpmf_rs::ImuType::Gyroscope,
            Self::GyroscopeMagnitude => gpmf_rs::ImuType::Gyroscope,
            | Self::None => gpmf_rs::ImuType::Unknown,
        }
    }
}

impl ImuType {
    pub fn is_magnitude(&self) -> bool {
        match self {
            ImuType::AccelerometerMagnitude
            | ImuType::GyroscopeMagnitude
            | ImuType::GravityMagnitude => true,
            _ => false,
        }
    }
}
