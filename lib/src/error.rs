//! Various MP4-related errors.

use std::{fmt, time::SystemTimeError};

use eaf_rs::EafError;
// use fit_rs::FitError; // skip for now
use gpmf_rs::GpmfError;
use gpx::errors::GpxError;
use insta_rs::InstaError;
use mp4iter::Mp4Error;

use crate::{DataType, SourceDevice, imu::{ImuAxis, ImuType}};

#[derive(Debug)]
pub enum GeoElanError {
    Mp4Error(Mp4Error),
    GpmfError(GpmfError),
    InstaError(InstaError),
    GeoJsonError(geojson::Error),
    GpkgError(rusqlite_gpkg::GpkgError),
    GpxError(gpx::errors::GpxError),
    VarError(std::env::VarError),
    Wkt(wkt::error::Error),
    WktFromStr(&'static str),
    SystemTimeError(SystemTimeError),
    DataTypeUnavailable(DataType),
    DataTypeUnavailableFordevice(DataType, SourceDevice),
    DerivePathError,
    DeriveFileNameError,
    DeriveOutputPathError,
    DeriveInputPathError,
    DeriveOutputDirError,
    ExportDirNotSet,
    DeriveInputDirError,
    EafTimeSeriesRangeError,
    GeometrySizeError,
    GeoShapeIncompatible,
    GeoTypeNotSet,
    UnknownDevice,
    UnsupportedDevice(String),
    DeviceMismatch,
    DeviceTelemetryMismatch,
    MissingDevice,
    MissingTelemetry,
    MissingCreationTime,
    MissingDuration,
    MissingTimestamp,
    MissingDatetime,
    MissingAttributeAltitude, // add more as necessary
    MissingAttributeDilutionOfPrecision, // add more as necessary
    MissingAttributeSatelliteLockLevel, // add more as necessary
    PlotInvalidCombination(String, String),
    PlotDataTypeNotSpecified,
    PlotInvalidYAxisType(String),
    PlotInvalidXAxisType(String),
    // FitError(FitError),
    VirbSessionIncomplete,
    EafError(EafError),
    MissingInDir(String),
    NoInput,
    NoSuchTier(String),
    EmptyTier(String),
    NoGeoData,
    NoImuData(ImuType),
    NoImuDuration(ImuType),
    NoImuRange(ImuAxis),
    NoWav,
    VideoTrackNumberMismatch,
    BaseNameError,
    IOError(std::io::Error),
    TimeFormatDescriptionError(time::error::InvalidFormatDescription),
    TimeParseError(time::error::Format),
    TimeError(time::Error),
    TryFromIntError(core::num::TryFromIntError),
    NotGoPro,
    NotInsta,
    NotVirb,
    /// Contextualize error.
    Context(Box<Self>, String)
}

impl GeoElanError {
    pub fn context(self, context: &str) -> Self {
        Self::Context(Box::new(self), context.to_string())
    }

    pub fn map_context(error: impl Into<Self>, context: &str) -> Self {
        Self::Context(Box::new(error.into()), context.to_string())
    }
}

impl std::error::Error for GeoElanError {}

impl fmt::Display for GeoElanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeoElanError::Mp4Error(error) => write!(f, "MP4 Error: {error}"),
            GeoElanError::GpmfError(error) => write!(f, "GoPro error: {}", error.to_string()),
            GeoElanError::InstaError(error) => write!(f, "insta360 error: {error}"),
            GeoElanError::GeoJsonError(error) => write!(f, "GeoJSON error: {error}"),
            GeoElanError::GpkgError(error) => write!(f, "Geopackage error: {error}"),
            GeoElanError::GpxError(error) => write!(f, "GPX error: {error}"),
            GeoElanError::VarError(error) => write!(f, "Env error: {error}"),
            GeoElanError::Wkt(error) => write!(f, "Wkt error: {error}"),
            GeoElanError::WktFromStr(error) => write!(f, "Wkt from str error: {error}"),
            GeoElanError::SystemTimeError(error) => write!(f, "System Time error: {error}"),
            GeoElanError::DataTypeUnavailable(datatype) => write!(f, "Data type '{}' not available", datatype.as_str()),
            GeoElanError::DataTypeUnavailableFordevice(datatype, device) => write!(f, "Data type '{}' is not available for '{}'", datatype.as_str(), device.as_str()),
            GeoElanError::DerivePathError => write!(f, "Failed to derive path"),
            GeoElanError::DeriveFileNameError => write!(f, "Failed to derive file name"),
            GeoElanError::DeriveOutputPathError => write!(f, "Failed to derive output path"),
            GeoElanError::DeriveInputPathError => write!(f, "Failed to derive input path"),
            GeoElanError::EafTimeSeriesRangeError => write!(f, "Failed to determine timeseries data range"),
            GeoElanError::DeriveOutputDirError => write!(f, "Failed to derive output dir"),
            GeoElanError::ExportDirNotSet => write!(f, "Export folder not set"),
            GeoElanError::DeriveInputDirError => write!(f, "Failed to derive input dir"),
            GeoElanError::GeometrySizeError => write!(f, "Not enough points to generate geometry"),
            GeoElanError::GeoShapeIncompatible => write!(f, "Opration does not support this geo shape"),
            GeoElanError::GeoTypeNotSet => write!(f, "Geo type is not set."),
            GeoElanError::UnknownDevice => write!(f, "Unknown device"),
            GeoElanError::UnsupportedDevice(dev) => write!(f, "Unsupported device {dev}"),
            GeoElanError::DeviceMismatch => write!(f, "Devices do not match. Ensure video files were recorded by the same model."),
            GeoElanError::DeviceTelemetryMismatch => write!(f, "Device does not match telemetry type."),
            GeoElanError::MissingDevice => write!(f, "Device not specified"),
            GeoElanError::MissingTelemetry => write!(f, "No telemetry data"),
            GeoElanError::MissingCreationTime => write!(f, "Can not determine start time of telemetry."),
            GeoElanError::MissingDuration => write!(f, "Can not determine duration of telemetry."),
            GeoElanError::PlotInvalidCombination(axis1, axis2) => write!(f, "Plot invalid combination: {axis1} can not be combined with {axis2}"),
            GeoElanError::PlotDataTypeNotSpecified => write!(f, "Plot error: Data type not specified"),
            GeoElanError::PlotInvalidXAxisType(t) => write!(f, "Plot error: '{t}' not a valid X-axis type"),
            GeoElanError::PlotInvalidYAxisType(t) => write!(f, "Plot error: '{t}' not a valid Y-axis type"),
            // GeoElanError::FitError(error) => write!(f, "FIT Error: {}", error.to_string()),
            GeoElanError::VirbSessionIncomplete => write!(f, "Failed to locate all required VIRB files"),
            GeoElanError::EafError(error) => write!(f, "EAF Error: {}", error.to_string()),
            GeoElanError::MissingInDir(msg) => write!(f, "No input location specified: {msg}"),
            GeoElanError::NoInput => write!(f, "No input data to process"),
            GeoElanError::NoSuchTier(id) => write!(f, "No ELAN tier with ID '{id}'"),
            GeoElanError::EmptyTier(id) => write!(f, "No annotations in ELAN tier with ID '{id}'"),
            GeoElanError::NoGeoData => write!(f, "No geo data to process"),
            GeoElanError::NoImuData(stype) => write!(f, "Failed to locate {stype}"),
            GeoElanError::NoImuDuration(stype) => write!(f, "Duration not set for {stype}"),
            GeoElanError::NoImuRange(axis) => write!(f, "Failed to derive value range for IMU axis {}", axis.to_str()),
            GeoElanError::NoWav => write!(f, "Failed to extract WAV file"),
            GeoElanError::VideoTrackNumberMismatch => write!(f, "Session clips have different number of video tracks"),
            GeoElanError::BaseNameError => write!(f, "Failed to determine base name for export files."),
            GeoElanError::IOError(error) => write!(f, "IOError: {} '{}'", error.kind(), error),
            Self::TimeFormatDescriptionError(error) => write!(f, "Failed to parse datetime format: {error}"),
            Self::TimeParseError(error) => write!(f, "Failed to parse datetime: {error}"),
            Self::TimeError(error) => write!(f, "Datetime error: {error}"),
            Self::TryFromIntError(error) => write!(f, "Failed to cast numerical value: {error}"),
            Self::MissingTimestamp => write!(f, "No timestamp set"),
            Self::MissingDatetime => write!(f, "No date time set"),
            Self::MissingAttributeAltitude => write!(f, "Altitude not set"),
            Self::MissingAttributeDilutionOfPrecision => write!(f, "Dilution of precision not set"),
            Self::MissingAttributeSatelliteLockLevel => write!(f, "Satellite lock level not set"),
            Self::NotGoPro => write!(f, "Not a GoPro file"),
            Self::NotInsta => write!(f, "Not a Insta file"),
            Self::NotVirb => write!(f, "Not a VIRB file"),
            Self::Context(error, context) => write!(f, "{context}: {error}"),
        }
    }
}

/// Converts std::io::Error to GeoElanError
impl From<std::io::Error> for GeoElanError {
    fn from(err: std::io::Error) -> Self {
        Self::IOError(err)
    }
}

/// Converts core::num::TryFromIntError to GeoElanError
impl From<core::num::TryFromIntError> for GeoElanError {
    fn from(err: core::num::TryFromIntError) -> Self {
        Self::TryFromIntError(err)
    }
}

/// Converts rusqlite_gpkg::GpkgError to GeoElanError
impl From<rusqlite_gpkg::GpkgError> for GeoElanError {
    fn from(err: rusqlite_gpkg::GpkgError) -> Self {
        Self::GpkgError(err)
    }
}

/// Converts std::time::SystemTimeError to GpmfError
impl From<std::time::SystemTimeError> for GeoElanError {
    fn from(err: std::time::SystemTimeError) -> Self {
        Self::SystemTimeError(err)
    }
}

/// Converts std::env::VarError to GeoElanError
impl From<std::env::VarError> for GeoElanError {
    fn from(err: std::env::VarError) -> Self {
        Self::VarError(err)
    }
}

/// Converts rusqlite_gpkg::GpkgError to GeoElanError
/// Note that this will not work for the Wkt::FromStr trait
/// implementation, which returns `&'static str`.
impl From<wkt::error::Error> for GeoElanError {
    fn from(err: wkt::error::Error) -> Self {
        Self::Wkt(err)
    }
}

/// Converts rusqlite_gpkg::GpkgError to GeoElanError
/// Note that this will not work for the Wkt::FromStr trait
/// implementation, which returns `&'static str`.
impl From<&'static str> for GeoElanError {
    fn from(err: &'static str) -> Self {
        Self::WktFromStr(err)
    }
}

/// Converts time::error::InvalidFormatDescription to GeoElanError
impl From<time::error::InvalidFormatDescription> for GeoElanError {
    fn from(err: time::error::InvalidFormatDescription) -> Self {
        Self::TimeFormatDescriptionError(err)
    }
}

/// Converts time::Error to GeoElanError
impl From<time::error::ComponentRange> for GeoElanError {
    fn from(err: time::error::ComponentRange) -> GeoElanError {
        GeoElanError::TimeError(time::Error::ComponentRange(err))
    }
}

/// Converts time::error::Format to GeoElanError
impl From<time::error::Format> for GeoElanError {
    fn from(err: time::error::Format) -> Self {
        Self::TimeParseError(err)
    }
}

/// Converts time::Error to GeoElanError
impl From<time::Error> for GeoElanError {
    fn from(err: time::Error) -> Self {
        Self::TimeError(err)
    }
}

/// Converts geojson::Error to GeoElanError
impl From<geojson::Error> for GeoElanError {
    fn from(err: geojson::Error) -> Self {
        Self::GeoJsonError(err)
    }
}

/// Converts GeoElanError to std::io::Error
impl From<GeoElanError> for std::io::Error {
    fn from(err: GeoElanError) -> Self {
        std::io::Error::new(std::io::ErrorKind::Other, err)
    }
}

/// Converts Mp4Error to GeoElanError
impl From<Mp4Error> for GeoElanError {
    fn from(err: Mp4Error) -> Self {
        Self::Mp4Error(err)
    }
}

// /// Converts FitError to GeoElanError
// impl From<FitError> for GeoElanError {
//     fn from(err: FitError) -> Self {
//         GeoElanError::FitError(err)
//     }
// }

/// Converts InsvError to GeoElanError
impl From<InstaError> for GeoElanError {
    fn from(err: InstaError) -> Self {
        GeoElanError::InstaError(err)
    }
}

/// Converts GpmfError to GeoElanError
impl From<GpmfError> for GeoElanError {
    fn from(err: GpmfError) -> Self {
        GeoElanError::GpmfError(err)
    }
}

/// Converts EafError to GeoElanError
impl From<EafError> for GeoElanError {
    fn from(err: EafError) -> Self {
        GeoElanError::EafError(err)
    }
}

/// Converts EafError to GeoElanError
impl From<GpxError> for GeoElanError {
    fn from(err: GpxError) -> Self {
        GeoElanError::GpxError(err)
    }
}

// /// Converts std::string::FromUtf8Error to GeoElanError
// /// (`&str` reqiures `std::str::Utf8Error`)
// impl From<std::string::FromUtf8Error> for GeoElanError {
//     fn from(err: std::string::FromUtf8Error) -> GeoElanError {
//         GeoElanError::Utf8Error(err)
//     }
// }

// /// Converts GeoElanError to std::io::Error
// impl From<GeoElanError> for std::io::Error {
//     fn from(err: GeoElanError) -> Self {
//         std::io::Error::new(std::io::ErrorKind::Other, err)
//     }
// }

// /// Converts binread::Error to GeoElanError
// impl From<binrw::Error> for GeoElanError {
//     fn from(err: binrw::Error) -> GeoElanError {
//         GeoElanError::BinReadError(err)
//     }
// }

// /// Converts TryFromIntError to GeoElanError
// impl From<TryFromIntError> for GeoElanError {
//     fn from(err: TryFromIntError) -> GeoElanError {
//         GeoElanError::TryFromInt(err)
//     }
// }
