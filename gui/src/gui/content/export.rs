use std::{error, fmt, path::{Path, PathBuf}};

use geoelan_lib::geo::GeoType;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Export {
    /// Export root dir as chosen by user.
    /// Another sub-dir will be generated inside
    /// this dir.
    pub root: Option<PathBuf>,
    pub geo_export_all: bool,
    pub geo_export_kml: bool,
    pub geo_export_geojson: bool,
    pub geo_export_gpx: bool,
    pub geo_export_geopackage: bool,
    pub geo_update_geopackage: bool,
    pub gps_satellite_lock_level_selected: Option<u32>,
    pub gps_dilution_of_precision_selected: Option<f64>,
    pub gps_geotype: GeoType,
    pub gps_downsample: Option<usize>,
    pub imu_export_accelerometer: bool,
    pub imu_export_gyroscope: bool,
    pub imu_downsample: Option<usize>,
    pub plot_export_csv: bool,
    pub elan_export_eaf: bool,
    pub elan_accelerometer: bool,
    pub elan_gyroscope: bool,
    pub elan_altitude: bool,
    pub elan_satellite_lock_level: bool,
    pub elan_dilution_of_precision: bool,
    pub elan_geotier: bool,
    pub status: ExportStatus,
}

impl Export {
    /// Sets default values.
    /// Root dir = None.
    /// Geo downsample = 10.
    /// IMU downsample = 20.
    pub fn ready(context: Option<&str>) -> Self {
        Self {
            root: None,
            geo_export_all: false,
            geo_export_kml: false,
            geo_export_geojson: false,
            geo_export_gpx: false,
            geo_export_geopackage: false,
            geo_update_geopackage: false,
            gps_satellite_lock_level_selected: None,
            gps_dilution_of_precision_selected: None,
            gps_geotype: GeoType::Point,
            // gps_downsample: None,
            gps_downsample: Some(10),
            imu_export_accelerometer: false,
            imu_export_gyroscope: false,
            imu_downsample: Some(20),
            plot_export_csv: false,
            elan_export_eaf: false,
            elan_accelerometer: false,
            elan_gyroscope: false,
            elan_altitude: false,
            elan_satellite_lock_level: false,
            elan_dilution_of_precision: false,
            elan_geotier: false,
            status: ExportStatus::Ready {context: context.map(String::from)},
        }
    }

    pub fn geo_formats_set(&self) -> bool {
        self.geo_export_all
        || self.geo_export_kml
        || self.geo_export_geojson
        || self.geo_export_gpx
        || self.geo_export_geopackage
    }

    pub fn clear_root(&mut self) {
        self.root = None;
    }

    pub fn set_root(&mut self, dir: &Path) {
        self.root = Some(dir.to_owned());
    }

    pub fn with_root(self, dir: &Path) -> Self {
        Self {
            root: Some(dir.to_owned()),
            ..self.to_owned()
        }
    }

    pub fn status(&self) -> &ExportStatus {
        &self.status
    }

    pub fn set_status(&mut self, status: &ExportStatus) {
        self.status = status.to_owned();
    }

    pub fn with_status(self, status: &ExportStatus) -> Self {
        Self {
            status: status.to_owned(),
            ..self.to_owned()
        }
    }

    pub fn with_processing_status(self, status: &ExportStatus) -> Self {
        Self {
            status: ExportStatus::Processing(Box::new(status.to_owned())),
            ..self.to_owned()
        }
    }

    /// Returns root dir, but only if the export succeeded.
    pub fn dir_success(&self) -> Option<&Path> {
        match &self.status {
            ExportStatus::Success {..} => self.root.as_deref(),
            _ => None,
        }
    }

    pub fn error(&self) -> Option<&str> {
        match &self.status {
            ExportStatus::Fail {context} => Some(context.as_str()),
            _ => None,
        }
    }

    pub fn fail(self, error: &dyn error::Error) -> Self {
        Self {
            status: ExportStatus::Fail {context: error.to_string()},
            ..self.to_owned()
        }
    }

    pub fn from_error(error: &dyn error::Error) -> Self {
        Self {
            root: None,
            geo_export_all: false,
            geo_export_kml: false,
            geo_export_geojson: false,
            geo_export_gpx: false,
            geo_export_geopackage: false,
            geo_update_geopackage: false,
            gps_satellite_lock_level_selected: None,
            gps_dilution_of_precision_selected: None,
            gps_geotype: GeoType::Point,
            gps_downsample: None,
            imu_export_accelerometer: false,
            imu_export_gyroscope: false,
            imu_downsample: None,
            plot_export_csv: false,
            elan_export_eaf: false,
            elan_accelerometer: false,
            elan_gyroscope: false,
            elan_altitude: false,
            elan_satellite_lock_level: false,
            elan_dilution_of_precision: false,
            elan_geotier: false,
            status: ExportStatus::Fail{context: error.to_string()}
        }
    }

    // pub fn next(&self) -> Option<&ExportStatus> {
    //     match &self.status {
    //         ExportStatus::Exporting(_, next) => Some(next),
    //         _ => None,
    //     }
    // }

    pub fn next(&self) -> Option<Self> {
        match &self.status {
            ExportStatus::Processing(next) => Some(Self {
                root: self.root.to_owned(),
                status: next.as_ref().to_owned(),
                ..self.to_owned()
            }),
            _ => None,
        }
    }

    // pub fn message(&self) -> Option<&str> {
    //     match &self.status {
    //         ExportStatus::Exporting(message, _) => Some(message.as_str()),
    //         _ => None,
    //     }
    // }

    pub fn success(&self) -> bool {
        match self.status {
            // ExportStatus::Success(_) => true,
            ExportStatus::Success {..} => true && self.dir_success().is_some(),
            _ => false
        }
    }

    pub fn export_failed(&self) -> bool {
        match self.status {
            ExportStatus::Fail{..} => true,
            _ => false
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExportStatus {
    Ready {context: Option<String>},
    Success {context: Option<String>},
    ExportElan,
    ExportGeoJson,
    ExportKml,
    ExportGpx,
    ExportGeoPackage,
    Processing(Box<Self>),
    Fail {context: String},
}

impl Default for ExportStatus {
    fn default() -> Self {
        Self::Ready { context: None }
    }
}

impl fmt::Display for ExportStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // ExportStatus::Idle => write!(f, "Idle"),
            ExportStatus::Ready{..} => write!(f, "Ready"),
            // ExportStatus::Success(_) => write!(f, "Success"),
            ExportStatus::Success{..} => write!(f, "Success"),
            ExportStatus::ExportElan => write!(f, "ELAN and companion files"),
            ExportStatus::ExportGeoJson => write!(f, "GeoJSON"),
            ExportStatus::ExportKml => write!(f, "KML"),
            ExportStatus::ExportGpx => write!(f, "GPX"),
            ExportStatus::ExportGeoPackage => write!(f, "GeoPackage"),
            ExportStatus::Processing(next) => write!(f, "Processing {next}"), // best option? recursive display()...?
            ExportStatus::Fail {context} => write!(f, "Export failed: {context}"),
        }
    }
}

impl ExportStatus {
    pub fn success(&self) -> bool {
        match self {
            ExportStatus::Success{..} => true,
            _ => false
        }
    }

    pub fn fail(&self) -> bool {
        match self {
            ExportStatus::Fail {..} => true,
            _ => false
        }
    }

    pub fn context_or_status(&self) -> String {
        self
            .context()
            .map(String::from)
            .unwrap_or(self.to_string())
    }

    pub fn context(&self) -> Option<&str> {
        match self {
            ExportStatus::Ready { context } => context.as_deref(),
            ExportStatus::Success { context } => context.as_deref(),
            ExportStatus::ExportElan => None,
            ExportStatus::ExportGeoJson => None,
            ExportStatus::ExportKml => None,
            ExportStatus::ExportGpx => None,
            ExportStatus::ExportGeoPackage => None,
            ExportStatus::Processing(export_status) => export_status.context(),
            ExportStatus::Fail { context } => Some(context.as_str()),
        }
    }

    // pub fn dir(&self) -> Option<PathBuf> {
    //     match self {
    //         ExportStatus::Success(dir) => Some(dir.to_path_buf()),
    //         _ => None,
    //     }
    // }
}
