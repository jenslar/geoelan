//! Determine camera model.

use std::{ffi::OsString, fmt::Display, path::Path};

// use fit_rs::VirbFile;
use gpmf_rs::DeviceName;
use insta_rs;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum SourceDevice {
    /// GoPro device name
    GoPro(gpmf_rs::DeviceName),
    GoProGeneric,
    /// Insta360.
    Insta360(insta_rs::Device),
    Insta360Generic,
    /// Unknown device
    #[default]
    Unknown,
}

impl Display for SourceDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourceDevice::GoPro(device_name) => write!(f, "GoPro {device_name}"),
            SourceDevice::GoProGeneric => write!(f, "GoPro"),
            SourceDevice::Insta360(device) => write!(f, "insta360 {}", device.to_string()),
            SourceDevice::Insta360Generic => write!(f, "insta360"),
            SourceDevice::Unknown => write!(f, "Unknown device"),
        }
    }
}

impl From<&str> for SourceDevice {
    fn from(kind: &str) -> Self {
        match kind {
            // "g" | "gopro" => Device::GoPro(gpmf_rs::DeviceName::default()),
            // "i" | "insta" => Device::Insta360(insta_rs::Device::default()),
            "g" | "gopro" => SourceDevice::GoProGeneric,
            "i" | "insta" => SourceDevice::Insta360Generic,
            _ => SourceDevice::Unknown,
        }
    }
}

impl From<&Path> for SourceDevice {
    fn from(path: &Path) -> Self {
        if let Ok(devname) = DeviceName::from_path(path) {
            return SourceDevice::GoPro(devname);
        }

        // reads section with magic number
        // if Insv::is_insta(path).unwrap_or(false) {
        //     return SourceDevice::Insta360
        // }
        // Note that this will read (but not parse) the entire telemetry section
        if let Ok(device) = insta_rs::Device::from_path(path) {
            return SourceDevice::Insta360(device);
        }

        return SourceDevice::Unknown;
    }
}

impl From<&OsString> for SourceDevice {
    fn from(kind: &OsString) -> Self {
        let kind_str = kind.to_string_lossy().to_string();
        match kind_str.trim() {
            "insta" => Self::Insta360(insta_rs::Device::default()),
            "gopro" => Self::GoPro(DeviceName::default()),
            _ => Self::Unknown,
        }
    }
}

impl From<&gpmf_rs::DeviceInfo> for SourceDevice {
    fn from(value: &gpmf_rs::DeviceInfo) -> Self {
        Self::GoPro(value.name.to_owned())
    }
}

impl From<&gpmf_rs::GoProFile> for SourceDevice {
    fn from(value: &gpmf_rs::GoProFile) -> Self {
        Self::GoPro(value.device.name.to_owned())
    }
}

impl From<&insta_rs::Device> for SourceDevice {
    fn from(value: &insta_rs::Device) -> Self {
        Self::Insta360(value.to_owned())
    }
}

impl From<&insta_rs::InstaFile> for SourceDevice {
    fn from(value: &insta_rs::InstaFile) -> Self {
        Self::Insta360(value.device())
    }
}

impl SourceDevice {
    pub fn from_path(path: &Path) -> Self {
        if let Ok(devname) = DeviceName::from_path(path) {
            return Self::GoPro(devname);
        }

        // Note that this will read (but no parse) the entire telemetry section
        if let Ok(device) = insta_rs::Device::from_path(path) {
            return Self::Insta360(device);
        }

        return Self::Unknown;
    }

    pub fn to_string(&self) -> String {
        match self {
            Self::GoPro(device_name) => device_name.to_string(),
            Self::GoProGeneric => "GoPro camera".to_string(),
            Self::Insta360(device) => device.to_string(),
            Self::Insta360Generic => "insta360 camera".to_string(),
            Self::Unknown => "Unknown device".to_string(),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::GoPro(device_name) => device_name.to_str(),
            Self::GoProGeneric => "GoPro camera",
            Self::Insta360(device) => device.as_str(),
            Self::Insta360Generic => "insta360 camera",
            Self::Unknown => "Unknown device",
        }
    }

    /// Returns the generic variant.
    pub fn generic(&self) -> Self {
        match self {
            SourceDevice::GoPro(_) => Self::GoProGeneric,
            SourceDevice::GoProGeneric => Self::GoProGeneric,
            SourceDevice::Insta360(_) => Self::Insta360Generic,
            SourceDevice::Insta360Generic => Self::Insta360Generic,
            SourceDevice::Unknown => Self::Unknown,
        }
    }

    pub fn is_gopro(&self) -> bool {
        matches!(self, &Self::GoPro(_)) || matches!(self, &Self::GoProGeneric)
    }

    pub fn is_insta(&self) -> bool {
        matches!(self, &Self::Insta360(_)) || matches!(self, &Self::Insta360Generic)
    }
}
