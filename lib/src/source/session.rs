use std::{path::{Path, PathBuf}};

use gpmf_rs::{GoProMultiSession, GoProSession};
use insta_rs::{InstaMultiSession, InstaSession};
use time::{Duration, PrimitiveDateTime};

use crate::{GeoElanError, SourceDevice};

#[derive(Debug, Default)]
pub enum SourceSession {
    GoPro(GoProSession),
    Insta360(InstaSession),
    #[default]
    None
}

impl SourceSession {
    pub fn single(
        device: &SourceDevice,
        source: &Path,
    ) -> Result<Self, GeoElanError> {
        match &device {
            SourceDevice::GoProGeneric
            | SourceDevice::GoPro(_) => Ok(Self::GoPro(GoProSession::single(source)?)),
            SourceDevice::Insta360Generic
            | SourceDevice::Insta360(_) => Ok(Self::Insta360(InstaSession::from_path(source)?)),
            SourceDevice::Unknown => Ok(Self::None),
        }
    }

    pub fn session(
        device: &SourceDevice,
        source: &Path,
        dir: Option<&Path>,
    ) -> Result<Self, GeoElanError> {
        match device {
            SourceDevice::GoProGeneric
            | SourceDevice::GoPro(_) => Ok(Self::GoPro(GoProSession::locate(source, dir, false)?)),
            SourceDevice::Insta360Generic
            | SourceDevice::Insta360(_) => Ok(Self::Insta360(InstaSession::locate(source, dir, false)?)),
            SourceDevice::Unknown => Err(GeoElanError::UnsupportedDevice(source.display().to_string())),
        }
    }

    pub fn id(&self) -> &[u8] {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.id(),
            Self::Insta360(insv_session) => insv_session.id(),
            Self::None => &[],
        }
    }

    pub fn id_hex(&self) -> String {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.id_hex(),
            Self::Insta360(insv_session) => insv_session.id_hex(),
            Self::None => String::new(),
        }
    }

    pub fn device(&self) -> Option<SourceDevice> {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.device().map(|d| SourceDevice::from(d)),
            Self::Insta360(insta_session) => insta_session.first().map(|s| SourceDevice::from(&s.device())),
            Self::None => None,
        }
    }

    pub fn duration(&self) -> Duration {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.duration(),
            Self::Insta360(insv_session) => insv_session.duration(),
            Self::None => Duration::default(),
        }
    }

    pub fn creation_time(&self) -> Option<PrimitiveDateTime> {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.creation_time(),
            Self::Insta360(insv_session) => insv_session.creation_time(),
            Self::None => None,
        }
    }

    pub fn resolution(&self) -> Option<(u16, u16)> {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.resolution(),
            Self::Insta360(insv_session) => Some(insv_session.resolution),
            Self::None => None,
        }
    }

    pub fn width(&self) -> Option<u16> {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.resolution().map(|r| r.0),
            Self::Insta360(insv_session) => Some(insv_session.resolution.0),
            Self::None => None,
        }
    }

    pub fn height(&self) -> Option<u16> {
        match self {
            Self::GoPro(go_pro_session) => go_pro_session.resolution().map(|r| r.1),
            Self::Insta360(insv_session) => Some(insv_session.resolution.1),
            Self::None => None,
        }
    }

    pub fn is_high_res(&self) -> bool {
        match self {
            Self::GoPro(go_pro_session) => !go_pro_session.is_low_res(),
            Self::Insta360(insv_session) => insv_session.is_high_res(),
            Self::None => false,
        }
    }

    pub fn paths(&self) -> Vec<&Path> {
        match self {
            Self::GoPro(session) => session.paths().collect(),
            Self::Insta360(session) => session.paths().collect(),
            Self::None => Vec::new()
        }
    }
    // pub fn paths2(&self) -> impl Iterator<Item = Pathbuf> {
    //     match self {
    //         Self::GoPro(session) => session.paths().map(|p| p.to_path_buf()),
    //         Self::Insta360(session) => session.paths().map(|p| PathBuf::from(p)),
    //         Self::None => Vec::new()
    //     }
    // }

    // pub fn files(&self) {
    //     match self {
    //         Self::GoPro(session) => session.files().map(|f| SourceFile::GoPro(f.to_owned())),
    //         Self::Insta360(session) => session.iter().map(move |f| SourceFile::Insta(f.to_owned())),
    //         Self::None => Vec::new()
    //     };
    // }

    /// Returns true if GPS data exists.
    /// May read from disk.
    pub fn has_geo(&self) -> Result<bool, GeoElanError> {
        match self {
            SourceSession::GoPro(go_pro_session) => Ok(go_pro_session.has_gps()?),
            SourceSession::Insta360(insta_session) => Ok(insta_session.has_geo()),
            SourceSession::None => Ok(false),
        }
    }

    pub fn first(&self) -> Option<&Path> {
        match self {
            Self::GoPro(session) => session.first().map(|f| f.source.as_path()),
            Self::Insta360(session) => session.first().map(|f| f.path()),
            Self::None => None,
        }
    }

    pub fn last(&self) -> Option<&Path> {
        match self {
            Self::GoPro(session) => session.last().map(|f| f.source.as_path()),
            Self::Insta360(session) => session.last().map(|f| f.path()),
            Self::None => None,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::GoPro(session) => session.len(),
            Self::Insta360(session) => session.len(),
            Self::None => 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }
}

#[derive(Debug, Default)]
pub enum SourceMultiSession {
    GoPro(GoProMultiSession),
    Insta(InstaMultiSession),
    #[default]
    None
}

impl SourceMultiSession {
    pub fn locate(source: &Path, dir: Option<&Path>) -> Result<Self, GeoElanError> {
        let device = SourceDevice::from_path(source);
        match device {
            SourceDevice::GoProGeneric
            | SourceDevice::GoPro(_) => Ok(Self::GoPro(GoProMultiSession::locate(source, dir, false)?)),
            SourceDevice::Insta360Generic
            | SourceDevice::Insta360(_) => Ok(Self::Insta(InstaMultiSession::locate(source, dir, false)?)),
            SourceDevice::Unknown => Err(GeoElanError::UnknownDevice),
        }
    }

    pub fn locate_all(dir: &Path, device: &SourceDevice) -> Result<Vec<Self>, GeoElanError> {
        match device {
            SourceDevice::GoPro(_)
            | SourceDevice::GoProGeneric => Ok(
                // GoProMultiSession::locate_all(dir, false)?
                GoProMultiSession::locate_all(dir, true)?
                    .into_iter()
                    .map(|ms| Self::GoPro(ms))
                    .collect()
            ),
            SourceDevice::Insta360(_)
            | SourceDevice::Insta360Generic => Ok(
                InstaMultiSession::locate_all(dir, false)?
                    .into_iter()
                    .map(|ms| Self::Insta(ms))
                    .collect()
            ),
            SourceDevice::Unknown => Ok(vec![Self::None]),
        }
    }

    pub fn paths_high_res(&self) -> Vec<PathBuf> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.high().paths().map(PathBuf::from).collect(),
            Self::Insta(insta_multi_session) => insta_multi_session.paths_high_res().map(PathBuf::from).collect(),
            Self::None => Vec::new(),
        }
    }

    pub fn paths_low_res(&self) -> Vec<PathBuf> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.low().paths().map(PathBuf::from).collect(),
            Self::Insta(insta_multi_session) => insta_multi_session.paths_low_res().map(PathBuf::from).collect(),
            Self::None => Vec::new(),
        }
    }

    pub fn id(&self) -> &[u8] {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.id(),
            Self::Insta(insta_multi_session) => insta_multi_session.id(),
            Self::None => &[],
        }
    }

    pub fn id_hex(&self) -> String {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.id_hex(),
            Self::Insta(insta_multi_session) => insta_multi_session.id_hex(),
            Self::None => String::new(),
        }
    }

    pub fn device(&self) -> Option<SourceDevice> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.device().map(|d| SourceDevice::from(d)),
            Self::Insta(insta_multi_session) => insta_multi_session.device().map(|d| SourceDevice::from(&d)),
            Self::None => None,
        }
    }

    pub fn duration(&self) -> Duration {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.duration(),
            Self::Insta(insta_multi_session) => insta_multi_session.duration(),
            Self::None => Duration::ZERO,
        }

    }
    pub fn creation_time(&self) -> Option<PrimitiveDateTime> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.creation_time(),
            Self::Insta(insta_multi_session) => insta_multi_session.creation_time(),
            Self::None => None,
        }
    }

    pub fn resolution_high(&self) -> Option<(u16, u16)> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.high().resolution(),
            Self::Insta(insta_multi_session) => Some(insta_multi_session.resolution_high()),
            Self::None => None,
        }
    }

    pub fn width_high(&self) -> Option<u16> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.high().resolution().map(|(w, _)| w),
            Self::Insta(insta_multi_session) => Some(insta_multi_session.width_high()),
            Self::None => None,
        }
    }

    pub fn height_high(&self) -> Option<u16> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            Self::GoPro(go_pro_multi_session) => go_pro_multi_session.high().resolution().map(|(_, h)| h),
            Self::Insta(insta_multi_session) => Some(insta_multi_session.height_high()),
            Self::None => None,
        }
    }

    pub fn resolution_low(&self) -> Option<(u16, u16)> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            SourceMultiSession::GoPro(go_pro_multi_session) => go_pro_multi_session.low().resolution(),
            SourceMultiSession::Insta(insta_multi_session) => Some(insta_multi_session.resolution_low()),
            SourceMultiSession::None => None,
        }
    }

    pub fn width_low(&self) -> Option<u16> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            SourceMultiSession::GoPro(go_pro_multi_session) => go_pro_multi_session.low().resolution().map(|(w, _)| w),
            SourceMultiSession::Insta(insta_multi_session) => Some(insta_multi_session.width_low()),
            SourceMultiSession::None => None,
        }
    }

    pub fn height_low(&self) -> Option<u16> {
        match self {
            // impl Trait results in distinct opaque type, i.e. impl Iterator<Item = &Path> are disticint for the two...
            SourceMultiSession::GoPro(go_pro_multi_session) => go_pro_multi_session.low().resolution().map(|(_, h)| h),
            SourceMultiSession::Insta(insta_multi_session) => Some(insta_multi_session.height_low()),
            SourceMultiSession::None => None,
        }
    }

    pub fn has_geo(&self) -> Result<bool, GeoElanError> {
        match self {
            SourceMultiSession::GoPro(go_pro_multi_session) => Ok(go_pro_multi_session.has_gps()?),
            SourceMultiSession::Insta(insta_multi_session) => Ok(insta_multi_session.has_geo()),
            SourceMultiSession::None => Ok(false),
        }
    }
}
