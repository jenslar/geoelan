use crate::imu::ImuType;

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum DataType {
    /// Geo coordinates.
    /// The relevant point type.
    Gps,
    Latitude,
    Longitude,
    Altitude,
    Accelerometer,
    AccelerometerMagnitude,
    Distance,
    TimestampSeconds,
    TimestampMilliseconds,
    TimestampDateTime,
    /// Sample count
    Count,
    Gyroscope,
    GyroscopeMagnitude,
    Gravity,
    GravityMagnitude,
    /// GoPro only
    SatelliteLockLevel,
    /// GoPro only
    DilutionOfPrecision,
    /// Speed
    Speed2d,
    /// Only VIRB logs velocity as a vector,
    /// other models only as scalar.
    Speed3d,
    /// Short for both
    /// accelerometer and gyroscope,
    Imu,
    #[default]
    None,
}

impl From<ImuType> for DataType {
    fn from(value: ImuType) -> Self {
        match value {
            ImuType::Accelerometer => Self::Accelerometer,
            ImuType::AccelerometerMagnitude => Self::AccelerometerMagnitude,
            ImuType::Gyroscope => Self::Gyroscope,
            ImuType::GyroscopeMagnitude => Self::GyroscopeMagnitude,
            ImuType::Gravity => Self::Gravity,
            ImuType::GravityMagnitude => Self::GravityMagnitude,
            ImuType::None => Self::None,
        }
    }
}

impl From<gpmf_rs::DataType> for DataType {
    fn from(value: gpmf_rs::DataType) -> Self {
        match value {
            gpmf_rs::DataType::Accelerometer => Self::Accelerometer,
            // gpmf_rs::DataType::AccelerometerUrf => todo!(), // unsure, Hero 5?
            gpmf_rs::DataType::Gps5
            | gpmf_rs::DataType::Gps9 => Self::Gps,
            gpmf_rs::DataType::GravityVector => Self::Gravity,
            gpmf_rs::DataType::Gyroscope
            | gpmf_rs::DataType::GyroscopeZxy => Self::Gyroscope,
            _ => Self::None,
        }
    }
}

impl From<gpmf_rs::ImuType> for DataType {
    fn from(value: gpmf_rs::ImuType) -> Self {
        match value {
            gpmf_rs::ImuType::Accelerometer => Self::Accelerometer,
            gpmf_rs::ImuType::GravityVector => Self::Gravity,
            gpmf_rs::ImuType::Gyroscope => Self::Gyroscope,
            gpmf_rs::ImuType::Unknown => Self::None,
        }
    }
}

impl From<insta_rs::RecordType> for DataType {
    fn from(value: insta_rs::RecordType) -> Self {
        match value {
            insta_rs::RecordType::Imu => Self::Imu,
            insta_rs::RecordType::Gps => Self::Gps,
            _ => todo!(),
        }
    }
}

impl From<&str> for DataType {
    fn from(value: &str) -> Self {
        match value {
            "acc" | "accelerometer" => Self::Accelerometer,
            "acc-mag"
            | "accelerometer-mag"
            | "accelerometer-magnitude" => Self::AccelerometerMagnitude,
            "gyr" | "gyroscope" => Self::Gyroscope,
            "gyr-mag"
            | "gyroscope-mag"
            | "gyroscope-magnitude" => Self::GyroscopeMagnitude,
            "grv" | "gravity" => Self::Gravity,
            "grv-mag"
            | "gravity-mag"
            | "gravity-magnitude" => Self::GravityMagnitude,
            "imu" => Self::Imu,
            "gps" => Self::Gps,
            "c" | "count" => Self::Count,
            "t" | "time-seconds" => Self::TimestampSeconds,
            "d" | "dst" | "distance" => Self::Distance,
            "lat" | "latitude" => Self::Latitude,
            "lon" | "longitude" => Self::Longitude,
            "alt" | "altitude" => Self::Altitude,
            "s2d" | "speed2d" => Self::Speed2d,
            "s3d" | "speed3d" => Self::Speed3d,
            "sll" | "lock-level" | "lock" | "satellite-lock-level" => Self::SatelliteLockLevel,
            "dop" | "dilution-of-precision" => Self::DilutionOfPrecision,
            _ => Self::None
        }
    }
}

impl DataType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DataType::Gps => "Gps",
            DataType::Latitude => "Latitude",
            DataType::Longitude => "Longitude",
            DataType::Altitude => "Altitude",
            DataType::Accelerometer => "Accelerometer",
            DataType::AccelerometerMagnitude => "Accelerometer, magnitude",
            DataType::Distance => "Distance",
            DataType::TimestampSeconds => "Timestamp",
            DataType::TimestampMilliseconds => "Timestamp",
            DataType::TimestampDateTime => "Datetime",
            DataType::Count => "Sample Count",
            DataType::Gyroscope => "Gyroscope",
            DataType::GyroscopeMagnitude => "Gyroscope, magnitude",
            DataType::Gravity => "Gravity Vector",
            DataType::GravityMagnitude => "Gravity Vector, magnitude",
            DataType::SatelliteLockLevel => "Satellite lock level",
            DataType::DilutionOfPrecision => "Dilution of precision",
            DataType::Speed2d => "Speed (2D)",
            DataType::Speed3d => "Speed (3D)",
            DataType::Imu => "Imu",
            DataType::None => "None",
        }
    }

    pub fn as_imu_type(&self) -> ImuType {
        match self {
            DataType::Accelerometer => ImuType::Accelerometer,
            DataType::AccelerometerMagnitude => ImuType::AccelerometerMagnitude,
            DataType::Gyroscope => ImuType::Gyroscope,
            DataType::GyroscopeMagnitude => ImuType::GyroscopeMagnitude,
            DataType::Gravity => ImuType::Gravity,
            DataType::GravityMagnitude => ImuType::GravityMagnitude,
            _ => ImuType::None,
        }
    }

    pub fn as_imu_type_vec(&self) -> Vec<ImuType> {
        match self {
            DataType::Accelerometer => vec![ImuType::Accelerometer],
            DataType::AccelerometerMagnitude => vec![ImuType::AccelerometerMagnitude],
            DataType::Gyroscope => vec![ImuType::Gyroscope],
            DataType::GyroscopeMagnitude => vec![ImuType::GyroscopeMagnitude],
            DataType::Gravity => vec![ImuType::Gravity],
            DataType::GravityMagnitude => vec![ImuType::GravityMagnitude],
            DataType::Imu => vec![ImuType::Accelerometer, ImuType::Gyroscope, ImuType::Gravity],
            _ => vec![],
        }
    }

    pub fn is_imu(&self) -> bool {
        match self {
            DataType::Accelerometer
            | DataType::AccelerometerMagnitude
            | DataType::Gyroscope
            | DataType::GyroscopeMagnitude
            | DataType::Gravity
            | DataType::GravityMagnitude
            | DataType::Imu => true,
            _ => false,
        }
    }

    pub fn units_short(&self) -> Option<&'static str> {
        match self {
            DataType::Gps => None,
            DataType::Latitude => Some("deg"),
            DataType::Longitude => Some("deg"),
            DataType::Altitude => Some("m"),
            DataType::Accelerometer => Some("m/s²"),
            DataType::AccelerometerMagnitude => None,
            DataType::Gyroscope => Some("deg/s²"),
            DataType::GyroscopeMagnitude => None,
            DataType::Imu => None,
            DataType::Distance => Some("m"),
            DataType::TimestampSeconds => Some("s"),
            DataType::TimestampMilliseconds => Some("ms"),
            DataType::TimestampDateTime => None,
            DataType::Count => None,
            DataType::Gravity => None,
            DataType::GravityMagnitude => None,
            DataType::SatelliteLockLevel => None,
            DataType::DilutionOfPrecision => None,
            DataType::Speed2d => Some("m/s"),
            DataType::Speed3d => Some("m/s"),
            DataType::None => None,
        }
    }

    pub fn units_long(&self) -> Option<&'static str> {
        match self {
            DataType::Gps => None,
            DataType::Latitude => Some("degrees"),
            DataType::Longitude => Some("degrees"),
            DataType::Altitude => Some("meters"),
            DataType::Accelerometer => Some("meters/second²"),
            DataType::AccelerometerMagnitude => None,
            DataType::Gyroscope => Some("degres/second²"),
            DataType::GyroscopeMagnitude => None,
            DataType::Imu => None,
            DataType::Distance => Some("meters"),
            DataType::TimestampSeconds => Some("seconds"),
            DataType::TimestampMilliseconds => Some("milliseconds"),
            DataType::TimestampDateTime => None,
            DataType::Count => None,
            DataType::Gravity => None,
            DataType::GravityMagnitude => None,
            DataType::SatelliteLockLevel => None,
            DataType::DilutionOfPrecision => None,
            DataType::Speed2d => Some("meters/second"),
            DataType::Speed3d => Some("meters/second"),
            DataType::None => None,
        }
    }

    /// Limit to valid plot X-axis types.
    pub fn plot_x_axis(&self) -> Self {
        match &self {
            Self::TimestampSeconds
            | Self::Distance => self.to_owned(),
            _ => Self::Count,
        }
    }

    /// Limit to valid plot Y-axis types.
    pub fn plot_y_axis(&self) -> DataType {
        match &self {
            Self::Accelerometer
            | Self::AccelerometerMagnitude
            | Self::Gyroscope
            | Self::GyroscopeMagnitude
            | Self::Gravity
            | Self::GravityMagnitude
            | Self::Latitude
            | Self::Longitude
            | Self::Altitude
            | Self::Speed2d
            | Self::Speed3d
            | Self::DilutionOfPrecision
            | Self::SatelliteLockLevel => self.to_owned(),
            _ => DataType::None,
        }
    }

    /// Generate plot label with short units.
    pub fn plot_label(&self) -> String {
        let units_str = match self.units_short() {
            Some(u) => format!(" ({u})"),
            None => "".to_string(),
        };

        format!("{}{units_str}", self.as_str())
    }

    pub fn is_none(&self) -> bool {
        self == &Self::None
    }
}
