use std::path::Path;

use gpmf_rs::GoProFile;
use insta_rs::InstaFile;
use time::{Duration, PrimitiveDateTime};

use crate::{SourceDevice, GeoElanError, source::telemetry::Telemetry};

#[derive(Debug, Default)]
pub enum SourceFile {
    GoPro(GoProFile),
    Insta(InstaFile),
    #[default]
    None,
}

impl SourceFile {
    pub fn new(path: &Path) -> Result<Self, GeoElanError>{
        let device = SourceDevice::from_path(path);

        match device {
            SourceDevice::GoPro(_)
            | SourceDevice::GoProGeneric => Ok(Self::GoPro(GoProFile::new(path)?)),
            SourceDevice::Insta360(_)
            | SourceDevice::Insta360Generic => Ok(Self::Insta(InstaFile::new(path)?)),
            SourceDevice::Unknown => Ok(Self::None),
        }
    }

    pub fn resolution(&self) -> Option<(u16, u16)> {
        match self {
            SourceFile::GoPro(go_pro_file) => Some(go_pro_file.resolution()),
            SourceFile::Insta(insta_file) => Some(insta_file.resolution),
            SourceFile::None => None,
        }
    }

    pub fn duration(&self) -> Option<Duration> {
        match self {
            SourceFile::GoPro(go_pro_file) => Some(go_pro_file.duration()),
            SourceFile::Insta(insta_file) => Some(insta_file.duration),
            SourceFile::None => None,
        }
    }

    pub fn file_id(&self) -> Option<Vec<u8>> {
        match self {
            SourceFile::GoPro(go_pro_file) => Some(go_pro_file.file_id().to_owned()),
            SourceFile::Insta(insta_file) => Some(insta_file.file_id.to_owned().into_bytes()),
            SourceFile::None => None,
        }
    }

    // pub fn session_id(&self) -> Option<Vec<u8>> {
    //     match self {
    //         SourceFile::GoPro(go_pro_file) => go_pro_file.session_id(),
    //         SourceFile::Insta(insta_file) => Some(insta_file.session_id),
    //         SourceFile::None => None,
    //     }
    // }

    pub fn device(&self) -> Option<SourceDevice> {
        match self {
            SourceFile::GoPro(go_pro_file) => Some(crate::SourceDevice::from(go_pro_file)),
            SourceFile::Insta(insta_file) => Some(crate::SourceDevice::from(insta_file)),
            SourceFile::None => None,
        }
    }

    pub fn creation_time(&self) -> Option<PrimitiveDateTime> {
        match self {
            SourceFile::GoPro(go_pro_file) => Some(go_pro_file.creation_time()),
            SourceFile::Insta(insta_file) => Some(insta_file.creation_time),
            SourceFile::None => None,
        }
    }

    pub fn telemetry(&self) -> Result<Telemetry, GeoElanError> {
        match self {
            SourceFile::GoPro(go_pro_file) => Ok(Telemetry::GoPro(go_pro_file.gpmf()?)),
            SourceFile::Insta(insta_file) => Ok(Telemetry::Insta(insta_file.telemetry.to_owned())),
            SourceFile::None => Err(GeoElanError::NoInput),
        }
    }
}
