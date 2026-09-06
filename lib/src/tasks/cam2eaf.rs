use std::path::{Path, PathBuf};

use log::info;

// use crate::{Device, GeoElanError, Scope, Source, eaf_from_paths, writefile};
use crate::{
    SourceDevice,
    GeoElanError,
    Scope,
    Source,
    eaf::eaf_from_source,
    writefile
};

// pub struct Cam2EafLib {
//     /// Unaltered GoPro/insta360 MP4 file.
//     pub video: PathBuf,
//     /// Input dir for locating files.
//     pub indir: Option<PathBuf>,
//     /// Output dir for resulting files.
//     pub outdir: PathBuf,
//     /// Custom FFmpeg path.
//     pub ffmpeg: PathBuf,
// }

/// Derives and joins all clips in
/// a single recording session and
/// generates an ELAN file with
/// joined media linked and optionally
/// inserts the GPS log as a tier.
///
/// Returns path to export folder.
///
/// TODO: Insert IMU data as timeseries.
pub fn cam2eaf_single(
    source: &mut Source,
    // outdir: &Path,
    outdir: Option<&Path>,
    ffmpeg: Option<&Path>,
    geo: bool,
    geo_satellite_lock_level: Option<u32>,
    geo_dilution_of_precision: Option<f64>,
    geo_downsample_factor: Option<usize>,
    // imu: bool,
    imu_accelerometer: bool,
    imu_gyroscope: bool,
    imu_downsample_factor: Option<usize>,
    // scope: &Scope
) -> Result<PathBuf, GeoElanError> {
    let dir = outdir
        .map(|p| p.to_path_buf())
        .or_else(|| source.parent().map(|p| p.to_path_buf()))
        .ok_or(GeoElanError::ExportDirNotSet)?;
    // println!("cam2eaf dir: {}", dir.display());
    let eaf = eaf_from_source(
        source,
        &dir,
        ffmpeg,
        geo,
        geo_downsample_factor,
        geo_satellite_lock_level,
        geo_dilution_of_precision,
        // imu,
        imu_accelerometer,
        imu_gyroscope,
        imu_downsample_factor,
    )?;
    let eaf_path = source.export_file_path(&dir, "eaf", true)?;
    // println!("cam2eaf eaf_path: {}", eaf_path.display());
    let eaf_dir = eaf_path
        .parent()
        .ok_or_else(|| GeoElanError::DeriveOutputDirError)?;
    // println!("cam2eaf eaf_dir: {}", eaf_dir.display());
    let eaf_str = eaf.to_string(Some(4))?;
    match writefile(eaf_str.as_bytes(), &eaf_path, false)? {
        true => info!("  Wrote {}", eaf_path.display()),
        false => info!("  User aborted writing {}", eaf_path.display()),
    }

    Ok(eaf_dir.to_path_buf())
}

pub fn cam2eaf_batch(
    device: &SourceDevice,
    indir: Option<&Path>,
    outdir: &Path,
    add_geotier: bool,
    satellite_lock_level: Option<u32>,
    dilution_of_precision: Option<f64>,
    ffmpeg: Option<&Path>,
    scope: &Scope
) {
    unimplemented!("geoelan_lib::tasks::cam2eaf::cam2eaf_batch N/Y implemented")
}
