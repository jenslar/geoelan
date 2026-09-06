//! GeoELAN core library for shared between the CLI and the GUI version.
//!
//! Contains functionality relating to supported devices, parsing device
//! telemetry (geo-data, IMU...), and ELAN.

pub mod device;
pub mod eaf;
pub mod geo;
pub mod imu;
pub mod plot;
mod source;
pub mod support;
pub mod logging;
mod error;
// shared tasks
mod tasks;
// #[cfg(test)]
// mod test;

pub use error::GeoElanError;
pub use source::{SourceFile, SourceSession, SourceMultiSession, Source, Scope, DataType, FileType};
pub use plot::GeoElanPlot;
pub(crate) use source::Media;
pub use device::SourceDevice;

// Re-exports
pub use time;
pub use geo_types;
pub use geojson;

// Various support functions and constants.
pub use support::{
    Units,
    confirm,
    writefile,
    has_extension,
    has_extension_any,
    filestem_as_str,
    filename_as_str,
    filename_truncate,
    affix_file_name,
    filename_startswith,
    paths,
    process_string,
    kml_vertices_valid,
    gps_lock_level_valid,
    duration2milliseconds,
};

// GeoELAN tasks/commands
pub use tasks::{
    cam2eaf_single,
    cam2eaf_batch,
    eaf2geo_from_eaf,
    eaf2geo_from_source,
};

// Logging subcriber initiatiors via tracing crate
pub use logging::{
    init_log_subscriber,
    init_logging_debug,
    init_logging_error,
    init_logging_info,
    init_logging_info_clean,
    init_logging_warn,
};

// Re-export mp4iter
pub use mp4iter::{
    Mp4,
    Mp4Error,
    Track,
    TrackIdentifier,
};

// Re-export Eaf crate
pub use eaf_rs::{
    Eaf,
    Tier,
    Annotation,
};

// Re-export GPMF crate
pub use gpmf_rs::{
    Gpmf,
    GoProFile,
    GoProSession,
    GoProMultiSession,
};

// Re-export INSV crate
pub use insta_rs::{
    InstaFile,
    InstaSession,
    InstaMultiSession,
};

// Re-export GeoPackage crate
pub use rusqlite_gpkg::{
    Gpkg,
    GpkgLayer,
    GpkgFeature,
};
