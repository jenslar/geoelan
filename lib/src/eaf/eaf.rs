use std::{fs::File, io::Write, path::{Path, PathBuf}};

use eaf_rs::{
    Color,
    Eaf,
    Pfsx,
    Range,
    SamplePosition,
    Tier,
    TimeSeriesConfig,
    Track,
    TrackProperty,
    TrackSource
};
use log::info;
use time::Duration;

use crate::{
    DataType, GeoElanError, Media, Source, affix_file_name, duration2milliseconds, geo::{GeoCluster, GeoMultiCluster, GeoPoint, GeoType}, imu::{Imu, ImuAxis, ImuType}, process_string,
};

/// Returns a list of tuples with tier IDs and number of annoations in that tier.
/// Geo-tiers are skipped. I.e. any tier with annotations that
/// can be converted to `GeoPoint`.
pub fn eaf_tier_id_len_list(eaf: &Eaf) -> Vec<(String, usize)> {
    eaf.tiers.iter()
        .filter_map(|t| {
            let maybe_point = t
                .first()
                .and_then(|a| GeoPoint::from_annotation(a));
            println!("{maybe_point:?}");
            match maybe_point.is_some() {
                true => None,
                false => Some((t.tier_id.to_owned(), t.len()))
            }
        })
        .collect::<Vec<_>>()
}

pub fn eaf_from_source(
    source: &mut Source,
    outdir: &Path,
    ffmpeg: Option<&Path>,
    geo: bool, // add coordinates + altitude timeseries
    geo_downsample_factor: Option<usize>,
    geo_min_satellite_lock_level: Option<u32>,
    geo_max_dilution_of_precision: Option<f64>,
    // imu: bool, // add accelerometer as timeseries
    imu_accelerometer: bool, // add accelerometer as timeseries
    imu_gyroscope: bool, // add accelerometer as timeseries
    imu_downsample_factor: Option<usize>,
) -> Result<Eaf, GeoElanError> {

    // geo + time series setup
    // ELAN only recognises .csv, regardless of actual delimiter
    let tsv_base_path = source.export_file_path(outdir, "csv", true)?;
    // println!("eaf_from_source tsv_base_path: {}", tsv_base_path.display());
    let mut timeseries_tracksources: Vec<TrackSource> = Vec::new();

    // Generate ELAN-file with or without GPS log.
    let mut lock_tsv_path: Option<PathBuf> = None;
    let mut dop_tsv_path: Option<PathBuf> = None;
    let mut altitude_tsv_path: Option<PathBuf> = None;

    let mut eaf = match geo {
        true => {
            let cluster = source.geo(geo_min_satellite_lock_level, geo_max_dilution_of_precision)?
                .downsample(geo_downsample_factor.unwrap_or(1), None);
            info!("  Extracted {} points (downsampled by {})", cluster.len(), geo_downsample_factor.unwrap_or(1));

            if geo {
                let altitude_tsv = cluster.altitude_to_tsv()?;
                let altitude_path = affix_file_name(&tsv_base_path, None, Some("-alt"), None, None);
                let mut file = File::create_new(&altitude_path)?;
                file.write_all(&altitude_tsv.as_bytes())?;
                info!("  Wrote altitude TSV-file to {}", altitude_path.display());
                timeseries_tracksources.push(eaf_timseries_tracksource_from_alt(
                    &cluster,
                    &altitude_path,
                )?);
                altitude_tsv_path = Some(altitude_path);

                // Satellite lock TSV
                if !source.device().is_gopro() {
                    info!("  Not a GoPro device: Skipping timeseries for GPS quality.");
                } else {
                    let lock_tsv = cluster.satellite_lock_level_to_tsv()?;
                    // println!("{lock_tsv}");
                    let lock_path = affix_file_name(&tsv_base_path, None, Some("-lock"), None, None);
                    let mut file = File::create_new(&lock_path)?;
                    file.write_all(&lock_tsv.as_bytes())?;
                    info!("  Wrote satellite lock level TSV-file to {}", lock_path.display());
                    timeseries_tracksources.push(eaf_timseries_tracksource_from_lock(
                        &cluster,
                        &lock_path,
                    )?);
                    lock_tsv_path = Some(lock_path);

                    // DOP tsv
                    let dop_tsv = cluster.dilution_of_precision_to_tsv()?;
                    let dop_path = affix_file_name(&tsv_base_path, None, Some("-dop"), None, None);
                    let mut file = File::create_new(&dop_path)?;
                    file.write_all(&dop_tsv.as_bytes())?;
                    info!("  Wrote dilution of precision TSV-file to {}", dop_path.display());
                    timeseries_tracksources.push(eaf_timseries_tracksource_from_dop(
                        &cluster,
                        &dop_path,
                    )?);
                    dop_tsv_path = Some(dop_path);
                }
            }

            let annotation_values = eaf_annotation_values_from_cluster(&cluster)?;
            let geotier_id = "geo";
            Eaf::from_values(&annotation_values, Some(geotier_id))?
        },
        false => Eaf::default(),
    };

    println!("eaf_from_source lock_base_path: {:?}", lock_tsv_path);
    println!("eaf_from_source dop_tsv_path: {:?}", dop_tsv_path);
    println!("eaf_from_source altitude_tsv_path: {:?}", altitude_tsv_path);

    // Link satellite lock timeseries
    if let Some(lock_path) = lock_tsv_path.take() {
        eaf.add_linked_file(&lock_path)?;
    }

    // Link dilution of precision timeseries
    if let Some(dop_path) = dop_tsv_path.take() {
        eaf.add_linked_file(&dop_path)?;
    }

    // Link altitude timeseries
    if let Some(alt_path) = altitude_tsv_path.take() {
        eaf.add_linked_file(&alt_path)?;
    }

    // Link IMU timeseries
    // if imu {
    if imu_accelerometer {
        // Generate accelerometer CSV + add time series track source
        let acc = source.imu(&ImuType::Accelerometer)?
            .downsample(imu_downsample_factor.unwrap_or(1));
        if let Some(df) = imu_downsample_factor.as_ref() {
            info!("  Downsampled accelerometer data {df} times to {} samples (X, Y, Z combined)", acc.len());
        } else {
            info!("  Extracted {} accelerometer samples (X, Y, Z combined)", acc.len());
        }
        let acc_tsv_path = acc.write_tsv(&tsv_base_path)?; // tab separated row x, y, z, seconds
        println!("eaf_from_source acc_tsv_path: {:?}", acc_tsv_path.display());
        eaf.add_linked_file(&acc_tsv_path)?;
        info!("  Wrote accelerometer TSV-file to {}", acc_tsv_path.display());
        timeseries_tracksources.push(eaf_timseries_tracksource_from_imu(&acc, &acc_tsv_path, 3)?);
    }
    if imu_gyroscope {
        // Generate gyroscope CSV + add time series track source
        let gyr = source.imu(&ImuType::Gyroscope)?
            .downsample(imu_downsample_factor.unwrap_or(1));
        if let Some(df) = imu_downsample_factor.as_ref() {
            info!("  Downsampled gyroscope data {df} times to {} samples (X, Y, Z combined)", gyr.len());
        } else {
            info!("  Extracted {} gyroscope samples (X, Y, Z combined)", gyr.len());
        }
        let gyr_tsv_path = gyr.write_tsv(&tsv_base_path)?; // tab separated row x, y, z, seconds
        println!("eaf_from_source gyr_tsv_path: {:?}", gyr_tsv_path.display());
        eaf.add_linked_file(&gyr_tsv_path)?;
        info!("  Wrote gyroscope TSV-file to {}", gyr_tsv_path.display());
        timeseries_tracksources.push(eaf_timseries_tracksource_from_imu(&gyr, &gyr_tsv_path, 3)?);
    }

    if !timeseries_tracksources.is_empty() {
        // Write timeseries config file (..._tsconf.xml)
        let config = TimeSeriesConfig::new().with_sources(&timeseries_tracksources);
        let config_base_path = source.export_file_path(outdir, "xml", true)?; // ELAN only recognises .csv, regardless of delimiter
        let config_path = affix_file_name(
            &config_base_path,
            None,
            Some("_tsconf"),
            None,
            None
        );
        config.write(&config_path, Some(4))?;
        eaf.add_linked_file(&config_path)?;
        info!("  Wrote ELAN time series configuration file to {}", config_path.display());
        // Write pfsx file adding timeseries panels
        let mut pfsx = Pfsx::default();
        config.sources().enumerate()
            .for_each(|(i, tsc)| {
                let names: Vec<_> = tsc.tracks().map(|t| t.name.to_owned()).collect();
                pfsx.add_timeseries_viewer(i+1, &names)
            });
        pfsx.add_timeseries_viewer_number_panels(config.sources_len() as i32);
        let pfsx_path = source.export_file_path(outdir, "pfsx", true)?;
        pfsx.write(&pfsx_path, Some(4))?;
        info!("  Wrote ELAN settings file to {}", pfsx_path.display());
    };

    // Join media files, add paths to eaf
    info!("  Joining clips, extracting audio...");
    // let (videos, audio) = Media::new(source, ffmpeg).join(&outdir, true)?;
    let (videos, audio) = Media::new(source, ffmpeg)?.join(&outdir, true)?;
    println!("VIDEOS: {videos:?}");
    println!("AUDIO: {audio:?}");
    videos.iter()
        .try_for_each(|video| eaf.add_media(&video, None))?;
    if let Some(aud) = audio.as_deref() {
        eaf.add_media(aud, videos.first().map(|p| p.as_path()))?;
    }

    Ok(eaf)
}

/// Returns ELAN annotation values from underlying points as `Vec<(VALUE, START_TIME, END_TIME)>`
/// with timestamps in milliseconds.
pub fn eaf_annotation_values_from_multicluster(
    multicluster: &GeoMultiCluster
) -> Result<Vec<(String, i64, i64)>, GeoElanError> {
    multicluster.iter_points()
        .map(|point| eaf_annotation_value_from_point(point))
        .collect()
}

/// Returns ELAN annotation values from underlying points as `Vec<(VALUE, START_TIME, END_TIME)>`
/// with timestamps in milliseconds.
pub fn eaf_annotation_values_from_cluster(
    cluster: &GeoCluster
) -> Result<Vec<(String, i64, i64)>, GeoElanError> {
    cluster.iter_points()
        .map(|point| eaf_annotation_value_from_point(point))
        .collect()
}

/// Returns ELAN annotation value from a point as `(VALUE, START_TIME, END_TIME)`
/// with timestamps in milliseconds.
pub fn eaf_annotation_value_from_point(
    point: &GeoPoint
) -> Result<(String, i64, i64), GeoElanError> {
    let duration = point.duration()
        .ok_or(GeoElanError::MissingTimestamp)?;
    let ts1 = point.timestamp()
        .ok_or(GeoElanError::MissingTimestamp)?;
    let ts2: Duration = ts1 + duration;
    let ts1_ms = i64::try_from(ts1.whole_milliseconds())?;
    let ts2_ms = i64::try_from(ts2.whole_milliseconds())?;
    let dt = point.datetime()
        .ok_or(GeoElanError::MissingDatetime)?;
    let value = format!(
        "LAT:{:.6};LON:{:.6};ALT:{:.1};TIME:{}",
        point.latitude(),
        point.longitude(),
        point.altitude().unwrap_or_default(),
        dt
    );
    Ok((value, ts1_ms, ts2_ms))
}

pub fn eaf_timseries_tracksource_from_imu(
    imu: &Imu,
    csv_path: &Path,
    time_column_index: usize,
) -> Result<TrackSource, GeoElanError> {
    let track_x = eaf_timseries_track_from_imu(imu, &ImuAxis::X)?;
    let track_y = eaf_timseries_track_from_imu(imu, &ImuAxis::Y)?;
    let track_z = eaf_timseries_track_from_imu(imu, &ImuAxis::Z)?;
    Ok(TrackSource::discontinuous(csv_path, time_column_index)?
        .with_tracks(vec![
            track_x,
            track_y,
            track_z,
        ]))
}

pub fn eaf_timseries_tracksource_from_alt(
    cluster: &GeoCluster,
    csv_path: &Path,
) -> Result<TrackSource, GeoElanError> {
    let track_x = eaf_timseries_track_from_alt(cluster)?;
    Ok(TrackSource::discontinuous(csv_path, 1)?
        .with_tracks(vec![
            track_x,
        ]))
}

pub fn eaf_timseries_tracksource_from_dop(
    cluster: &GeoCluster,
    csv_path: &Path,
) -> Result<TrackSource, GeoElanError> {
    let track_x = eaf_timseries_track_from_dop(cluster)?;
    Ok(TrackSource::discontinuous(csv_path, 1)?
        .with_tracks(vec![
            track_x,
        ]))
}

pub fn eaf_timseries_tracksource_from_lock(
    cluster: &GeoCluster,
    csv_path: &Path,
) -> Result<TrackSource, GeoElanError> {
    let track_x = eaf_timseries_track_from_lock(cluster)?;
    Ok(TrackSource::discontinuous(csv_path, 1)?
        .with_tracks(vec![
            track_x,
        ]))
}

pub fn eaf_timseries_track_from_alt(
    cluster: &GeoCluster
) -> Result<Track, GeoElanError> {
    let dop = cluster
        .altitude_t()
        .map(|(dop, dur)| Ok((
            dop.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?,
            duration2milliseconds(dur.ok_or(GeoElanError::MissingTimestamp)?)
        )))
        .collect::<Result<Vec<(f64, i64)>, GeoElanError>>()?;

    let maybe_max = dop
        .iter()
        .max_by(|(dop_a, _), (dop_b, _)| dop_a.total_cmp(dop_b))
        .map(|(dop, _)| dop);
    let maybe_min = dop
        .iter()
        .min_by(|(dop_a, _), (dop_b, _)| dop_a.total_cmp(dop_b))
        .map(|(dop, _)| dop);
    let (min, max) = match (maybe_min, maybe_max) {
        (Some(mn), Some(mx)) => (mn, mx),
        _ => return Err(GeoElanError::EafTimeSeriesRangeError)
    };

    Ok(Track {
        derivative: 0,
        name: "altitude".to_owned(),
        property: TrackProperty {
            key: "detect-range".to_owned(),
            value: "true".to_owned(),
        },
        sample_position: SamplePosition::new(0, 0),
        description: None,
        units: None,
        range: Range::new(*min, *max),
        color: Color::red(),
    })
}

pub fn eaf_timseries_track_from_dop(
    cluster: &GeoCluster
) -> Result<Track, GeoElanError> {
    let dop = cluster
        .dilution_of_precision_t()
        .map(|(dop, dur)| Ok((
            dop.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?,
            duration2milliseconds(dur.ok_or(GeoElanError::MissingTimestamp)?)
        )))
        .collect::<Result<Vec<(f64, i64)>, GeoElanError>>()?;

    let maybe_max = dop
        .iter()
        .max_by(|(dop_a, _), (dop_b, _)| dop_a.total_cmp(dop_b))
        .map(|(dop, _)| dop);
    let maybe_min = dop
        .iter()
        .min_by(|(dop_a, _), (dop_b, _)| dop_a.total_cmp(dop_b))
        .map(|(dop, _)| dop);
    let (min, max) = match (maybe_min, maybe_max) {
        (Some(mn), Some(mx)) => (mn, mx),
        _ => return Err(GeoElanError::EafTimeSeriesRangeError)
    };

    Ok(Track {
        derivative: 0,
        name: "dilution_of_precision".to_owned(),
        property: TrackProperty {
            key: "detect-range".to_owned(),
            value: "true".to_owned(),
        },
        sample_position: SamplePosition::new(0, 0),
        description: None,
        units: None,
        range: Range::new(*min, *max),
        color: Color::red(),
    })
}

pub fn eaf_timseries_track_from_lock(
    cluster: &GeoCluster
) -> Result<Track, GeoElanError> {
    let lock = cluster
        .satellite_lock_level_t()
        .map(|(lock, dur)| Ok((
            // need to convert to f64 here...
            lock.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?.as_f64(),
            duration2milliseconds(dur.ok_or(GeoElanError::MissingTimestamp)?)
        )))
        .collect::<Result<Vec<(f64, i64)>, GeoElanError>>()?;

    let maybe_max = lock
        .iter()
        .max_by(|(lock_a, _), (lock_b, _)| lock_a.total_cmp(lock_b))
        .map(|(lock, _)| lock);
    let maybe_min = lock
        .iter()
        .min_by(|(lock_a, _), (lock_b, _)| lock_a.total_cmp(lock_b))
        .map(|(lock, _)| lock);
    let (min, max) = match (maybe_min, maybe_max) {
        (Some(mn), Some(mx)) => (mn, mx),
        _ => return Err(GeoElanError::EafTimeSeriesRangeError)
    };

    Ok(Track {
        derivative: 0,
        name: "satellite_lock_level".to_owned(),
        property: TrackProperty {
            key: "detect-range".to_owned(),
            value: "true".to_owned(),
        },
        sample_position: SamplePosition::new(0, 0),
        description: None,
        units: None,
        range: Range::new(*min, *max),
        color: Color::blue(),
    })
}

pub fn eaf_timseries_track_from_imu(
    imu: &Imu,
    axis: &ImuAxis,
) -> Result<Track, GeoElanError> {

    let (maybe_min, maybe_max, color) = match axis {
        ImuAxis::X => (imu.x_min(), imu.x_max(), Color::red()),
        ImuAxis::Y => (imu.y_min(), imu.y_max(), Color::blue()),
        ImuAxis::Z => (imu.z_min(), imu.z_max(), Color::black()),
        ImuAxis::Time => (None, None, Color::green()),
    };
    let (min, max) = match (maybe_min, maybe_max) {
        (Some(mn), Some(mx)) => (mn, mx),
        _ => return Err(GeoElanError::NoImuRange(axis.to_owned()))
    };

    let imu_type = match imu.imutype() {
        ImuType::Accelerometer => "accelerometer",
        ImuType::AccelerometerMagnitude => "accelerometer-mag",
        ImuType::Gyroscope => "gyroscope",
        ImuType::GyroscopeMagnitude => "gyroscope-mag",
        ImuType::Gravity => "gravity",
        ImuType::GravityMagnitude => "gravity-mag",
        ImuType::None => "",
    };

    Ok(Track {
        derivative: 0,
        name: format!("{}_{}", imu_type, axis.to_str()),
        property: TrackProperty {
            key: "detect-range".to_owned(),
            value: "true".to_owned(),
        },
        sample_position: SamplePosition::new(axis.index(), 0),
        description: None,
        units: None,
        range: Range::new(min, max),
        color,
    })
}

/// Note: this is a CLI only function and requires user input.
/// info!() has been replaced with println!() for this reason.
pub fn eaf_select_tier<'a>(eaf: &'a Eaf, tier_type: &'a str, no_tokenized: bool) -> Result<&'a Tier, GeoElanError> {
    println!("Select {tier_type} tier:");
    println!("      ID{}Parent              Tokenized  Annotations  Tokens unique/total  Participant     Annotator       Start of first annotation", " ".repeat(19));
    for (i, tier) in eaf.tiers.iter().enumerate() {
        println!(
            "  {:2}. {:21}{:21}{:5}      {:>9}     {:>6} / {:<6}    {:15} {:15} {}",
            i + 1,
            process_string(&tier.tier_id, None, None, None, Some(20)),
            process_string(
                tier.parent_ref.as_deref().unwrap_or("None"),
                None,
                None,
                None,
                Some(20)
            ),
            tier.is_tokenized(),
            tier.len(),
            tier.tokens(None, None, true, true).len(),
            tier.tokens(None, None, false, false).len(),
            process_string(
                tier.participant.as_deref().unwrap_or("None"),
                None,
                None,
                None,
                Some(15)
            ),
            process_string(
                tier.annotator.as_deref().unwrap_or("None"),
                None,
                None,
                None,
                Some(15)
            ),
            tier.annotations
                .first()
                .map(|a| {
                    format!(
                        "'{} ...'",
                        process_string(&a.value().to_string(), None, None, None, Some(30))
                    )
                })
                .unwrap_or("[empty]".to_owned())
        );
    }

    loop {
        print!("> ");
        std::io::stdout().flush()?;
        let mut buffer = String::new();
        std::io::stdin().read_line(&mut buffer)?;
        match buffer.trim_end().parse::<usize>() {
            Ok(i) => {
                match eaf.tiers.get(i - 1) {
                    // check if selected tier or any parent tier is tokenized
                    Some(t) => {
                        if eaf.is_tokenized(&t.tier_id, true)? && no_tokenized {
                            println!(
                                "(!) '{}' or one of its parents is tokenized. ['ctrl + c' to exit]",
                                t.tier_id
                            );
                        } else {
                            return Ok(t);
                        }
                    }
                    None => println!("(!) No such tier. ['ctrl + c' to exit]"),
                }
            }
            Err(_) => println!("(!) Not a number. ['ctrl + c' to exit]"),
        }
    }
}

/// Generates geometry shape from cluster.
/// The cluster is assumed to be downsampled,
/// and filtered (dop, lock) at this point.
pub fn eaf_tier_to_geoshape_from_cluster(
    cluster: &GeoCluster,
    geotype: &GeoType,
    eaf_feature_tier: &Tier,
) -> Result<(), GeoElanError> {
    if eaf_feature_tier.is_empty() {
        return Err(GeoElanError::EmptyTier(eaf_feature_tier.tier_id.to_owned()));
    }

    Ok(())
}

pub fn eaf_add_descriptions_to_cluster(
    cluster: &mut GeoCluster,
    feature_tier: &Tier,
) {
}
