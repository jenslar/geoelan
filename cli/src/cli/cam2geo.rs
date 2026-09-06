use std::{env::current_dir, path::{Path, PathBuf}};

use clap::{Args, builder::ArgPredicate};
use geoelan_lib::{
    DataType, FileType, GeoElanError, Gpkg, Scope, Source, affix_file_name, confirm, geo::{GeoCluster, GeoShape, GeoType, gpx_write, kml_to_string}, imu::ImuType, init_logging_info_clean, writefile
};
use log::{error, info};

use geoelan_lib::gps_lock_level_valid;

#[derive(Args, Debug, Clone)]
#[command(
    name = "cam2geo",
    about = "Extracts the GPS-log and/or IMU data from one or more sources, and exports these into various formats.",
    term_width = 80,
)]
pub struct Cam2geo {
    // General

    #[arg(
        help = "Original GoPro/insta360 MP4-file.",
        long = "source", short,
    )]
    pub source_path: PathBuf,

    #[arg(
        help = "Input directory for locating files.",
        long, short,
        value_name = "DIR"
    )]
    pub indir: Option<PathBuf>,

    #[arg(
        help = "Output directory for resulting files. Defaults to input video directory.",
        long, short,
        value_name = "DIR"
    )]
    pub outdir: Option<PathBuf>,

    /// Default to locating all clips in the recording session.
    #[arg(
        help = "Do not locate remaining clips in session, consider only the single, specifed clip.",
        long,
    )]
    pub single: bool,

    #[arg(
        help = "GeoPackage file to update.",
        long = "gpkg",
        conflicts_with_all = [
            "export",
            "export-dir",
        ],
    )]
    pub gpkg_update_path: Option<PathBuf>,

    #[arg(
        help = "Name of GeoPackage layer to update. If not specified, a new layer named after input files will be created.",
        long = "gpkg-layer",
        visible_alias = "layer",
        conflicts_with_all = [
            "export",
            "export-dir",
        ],
        requires = "update-gpkg",
    )]
    pub gpkg_layer_name: Option<String>,

    #[arg(
        // help = "Geo-data export format. 'gpkg-batch' will generate or update a single GeoPackage file from all located sources. 'all' will generate separate KML, GeoJSON, and GeoPackage files for each source.",
        help = "Geo-data export format. 'all' will generate separate KML, GeoJSON, GPX and GeoPackage files.",
        long = "export-gps",
        visible_alias = "gps",
        value_name = "FILE-FORMAT",
        conflicts_with_all = [
            "update-gpkg",
            "export-csv"
        ],
        value_parser = [
            "gpkg",
            "gpx",
            "kml",
            "json",
            "all"
        ]
    )]
    pub export_gps: Option<String>,

    #[arg(
        help = "Print formatted GPS log.",
        long = "print-gps",
    )]
    print_gps: bool,

    #[arg(
        help = "Print formatted IMU data.",
        long = "print-imu",
        value_name = "DATA-TYPE",
        value_parser = [
            "acc", "accelerometer",
            "gyr", "gyroscope",
            // "mag", "magnetometer", // VIRB + GoPro Fusion only
            "grv", "gravity",      // GoPro only
            // "bar", "barometer"     // VIRB only
        ],
        conflicts_with_all = ["print-gps", "export-gps"]
    )]
    print_imu: Option<String>,

    #[arg(
        help = "Export geo and/or IMU data to CSV-file.",
        long = "export-csv",
        visible_alias = "csv",
        value_name = "DATA-TYPE",
        value_parser = [
            "acc", "accelerometer",
            "gyr", "gyroscope",
            // "mag", "magnetometer", // VIRB + GoPro Fusion only
            "grv", "gravity", // GoPro only
            "imu", // GoPro, insta360 export acc, gyr (and grv if gopro)
            // "bar", "barometer"     // VIRB
            "geo",
            "all", // export imu + gps + grv
        ],
    )]
    export_csv: Option<String>,

    #[arg(
        help = "Geometry export options. Points or polyline.",
        long,
        default_value = "point",
        // TODO change below to parse/cast to enum
        value_parser = [
            "point", "p",
            "line", "l",
        ],
    )]
    geometry: Option<String>,

    #[arg(
        help = "Downsample factor for exported data. If set to 10, 1000 logged points are downsampled to 100 and so on.",
        short = 'd', long = "downsample",
        value_name = "DOWNSAMPLE-FACTOR",
    )]
    downsample_factor: Option<usize>,

    #[arg(
        help = "[GOPRO | GPS] Satellite lock level, 0, 2, 3 (No lock, 2D, 3D). Lower limit. Ideally 3.",
        long = "satellite-lock-level",
        visible_alias = "lock",
        default_value_if(
            "optimal_gps",
            ArgPredicate::IsPresent,
            "3"
        ),
        value_parser = gps_lock_level_valid,
    )]
    satellite_lock_level: Option<u32>,

    #[arg(
        help = "[GOPRO | GPS] Dilution of precision. Upper limit. Ideally < 5.",
        long = "dilution-of-precision",
        visible_alias = "dop",
        default_value_if(
            "optimal_gps",
            ArgPredicate::IsPresent,
            "5.0"
        ),
    )]
    dilution_of_precision: Option<f64>,

    #[arg(
        help = "[GOPRO | GPS] Set satellite lock level to minimum 3D lock and dilution of precision to maximum 5.0.",
        long,
        visible_alias = "opt",
    )]
    optimal_gps:bool,

    // #[arg(
    //     help = "Garmin FIT-file.", -> now --source
    //     short = 'f', long = "fit",
    //     required_unless_present_any = ["video", "gpmf"],
    //     conflicts_with = "gpmf",
    // )]
    // garmin_fit: Option<PathBuf>,
}

impl Cam2geo {
    pub fn run(&self) -> Result<(), GeoElanError> {
        init_logging_info_clean();

        let mut source = self.source()?;
        info!("\nFiles in session:");
        for (i, path) in source.paths().iter().enumerate() {
            info!("  {:2}. {}", i+1, path.display());
        }

        // Update GeoPackage
        if let Some(gpkg_path) = self.gpkg_update_path.as_deref() {
            info!("── Geopackage ──");
            info!("  Updating {}", gpkg_path.display());
            let gpkg = Gpkg::open(gpkg_path)?;
            return source.geopackage_update(
                &gpkg,
                Some(&self.geotype()),
                None,
                self.downsample_factor,
                self.satellite_lock_level,
                self.dilution_of_precision,
            )
        }

        if self.export_gps.is_some() {
            info!("── Geo data export ──");
            return self.export_gps(Some(&mut source))
        }

        // GPS + IMU on CSV form
        if self.export_csv.is_some() {
            info!("── CSV export ──");
            return self.export_csv(Some(&mut source))
        }

        if self.print_gps {
            return self.print_gps(Some(&mut source))
        }

        if self.print_imu.is_some() {
            return self.print_imu(Some(&mut source))
        }

        // Geo with no constraints
        // since we want an overview
        // of the raw data
        let geo = source.geo(
            None,
            None,
        )?;
        if geo.len() == 0 {
            info!("No points logged.");
            return Ok(())
        }

        info!("\nDevice:        {}", source.device().to_string());
        info!("Resolution:    {}x{}", source.width(), source.height());
        info!("Creation time: {}", source.creation_time.to_string());
        info!("Duration:      {}min {}s", source.duration.whole_minutes().to_string(), source.duration.subsec_milliseconds() as f64 / 1000.);

        info!("\nPoints:   {}", geo.len());
        info!("Distance: {:.2} km", geo.distance());
        if source.device().is_gopro() {
            info!("Satellite lock level:");
            let pruned_0 = geo
                .iter_points()
                // silent discard but dop and lock was previously
                // set to MIN/MAX for non-gopro points to pass other filters so...
                .filter_map(|p| Some(p.satellite_lock_level()? as u32 == 0))
                .collect::<Vec<_>>();
            info!("        None: {:6} points ({:3.2}%)",
                pruned_0.len(),
                (pruned_0.len() as f64 / geo.len() as f64) * 100.
            );
            let pruned_2d = geo
                .iter_points()
                .filter_map(|p| Some(p.satellite_lock_level()? as u32 >= 2))
                .collect::<Vec<_>>();
            info!("      Min 2D: {:6} points ({:3.2}%)",
                pruned_2d.len(),
                (pruned_2d.len() as f64 / geo.len() as f64) * 100.
            );
            let pruned_3d = geo
                .iter_points()
                .filter_map(|p| Some(p.satellite_lock_level()? as u32 == 3))
                .collect::<Vec<_>>();
            info!("          3D: {:6} points ({:3.2}%)",
                pruned_3d.len(),
                (pruned_3d.len() as f64 / geo.len() as f64) * 100.
            );
            if let Some(lock) = self.satellite_lock_level {
                let pruned_custom = geo
                    .iter_points()
                    .filter_map(|p| Some(p.satellite_lock_level()? as u32 >= lock))
                    .collect::<Vec<_>>();
                info!(" Custom lock: {:6} points ({:3.2}% at min {lock} lock level)",
                    pruned_custom.len(),
                    (pruned_custom.len() as f64 / geo.len() as f64) * 100.
                );

            }
            let dop_5 = geo
                .iter_points()
                .filter_map(|p| Some(p.dilution_of_precision()? <= 5.))
                .collect::<Vec<_>>();
            info!("Dilution of precision:");
            info!("       Max 5: {:6} points ({:3.2}%)",
                dop_5.len(),
                (dop_5.len() as f64 / geo.len() as f64) * 100.
            );
            let dop_10 = geo
                .iter_points()
                .filter_map(|p| Some(p.dilution_of_precision()? <= 10.))
                .collect::<Vec<_>>();
            info!("      Max 10: {:6} points ({:3.2}%)",
                dop_10.len(),
                (dop_10.len() as f64 / geo.len() as f64) * 100.
            );
            let dop_20 = geo
                .iter_points()
                .filter_map(|p| Some(p.dilution_of_precision()? <= 20.))
                .collect::<Vec<_>>();
            info!("      Max 20: {:6} points ({:3.2}%)",
                dop_20.len(),
                (dop_20.len() as f64 / geo.len() as f64) * 100.
            );
            if let Some(dop) = self.dilution_of_precision {
                let pruned_custom = geo
                    .iter_points()
                    .filter_map(|p| Some(p.dilution_of_precision()? <= dop))
                    .collect::<Vec<_>>();
                info!("  Custom DOP: {:6} points ({:3.2}% at max {dop} DOP level)",
                    pruned_custom.len(),
                    (pruned_custom.len() as f64 / geo.len() as f64) * 100.
                );

            }
            if self.dilution_of_precision.is_some() || self.satellite_lock_level.is_some() {
            info!("Custom satellite lock level (min {}) + dilution of precision (max {}):",
                self.satellite_lock_level.unwrap_or_default(),
                self.dilution_of_precision.unwrap_or_default(),
            );
                let raw_len = geo.len();
                let pruned_custom = geo.prune(
                    self.satellite_lock_level,
                    self.dilution_of_precision
                );
                info!("              {:6} points ({:.2}%)",
                    pruned_custom.len(),
                    (pruned_custom.len() as f64 /raw_len as f64) * 100.
                )
            }
        }

        Ok(())
    }

    pub fn source(&self) -> Result<Source, GeoElanError> {
        Source::new(&self.source_path, self.indir.as_deref(), &self.scope())
    }

    pub fn scope(&self) -> Scope {
        match self.single {
            true => Scope::File,
            false => Scope::Session,
        }
    }

    fn geoformat(&self) -> Vec<FileType> {
        if let Some(format) = self.export_gps.as_deref() {
            match format.to_lowercase().as_str() {
                "gpkg" => vec![FileType::Gpkg],
                "gpx" => vec![FileType::Gpx],
                "kml" => vec![FileType::Kml],
                "json" => vec![FileType::GeoJson],
                "all" => vec![
                    FileType::Gpkg,
                    FileType::Gpx,
                    FileType::Kml,
                    FileType::GeoJson
                ],
                _ => Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    /// Returns export base dir prioritised as follows:
    /// 1. Specified output dir (arg)
    /// 2. Parent dir of source file
    /// 3. Working dir
    fn outdir(&self) -> Result<PathBuf, GeoElanError> {
        if let Some(dir) = self.outdir.as_deref().or(self.source_path.parent()) {
            Ok(dir.to_owned())
        } else {
            Ok(current_dir()?)
        }
    }

    pub fn geotype(&self) -> GeoType {
        match self.geometry.as_deref() {
            Some("point" | "p") => GeoType::Point,
            Some("line" | "l") => GeoType::LineString,
            _ => GeoType::Point,
        }
    }

    pub fn geoshape(
        &self,
        source_opt: Option<&mut Source>,
    ) -> Result<GeoShape, GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        source.geoshape(
            None,
            Some(&self.geotype()),
            self.satellite_lock_level,
            self.dilution_of_precision,
            self.downsample_factor
        )
    }

    pub fn geo(&self, source_opt: Option<&mut Source>) -> Result<GeoCluster, GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        source.geo(
            self.satellite_lock_level,
            self.dilution_of_precision
        )
    }

    fn export_gps(&self, source_opt: Option<&mut Source>) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        // generate and use geoshape instead of reading from disk
        // multiple times
        let geoshape = self.geoshape(Some(source))?;
        let outdir = self.outdir()?;
        let name = source.basename();
        for filetype in self.geoformat().iter() {
            match filetype {
                FileType::Kml => {
                    let path = source.export_file_path(&outdir, "kml", true)?;
                    match self.write_kml(&geoshape, &path, name.as_deref())? {
                        true => info!("  Wrote {}", path.display()),
                        false => info!("  Aborted KML export"),
                    }
                },
                FileType::GeoJson => {
                    let path = source.export_file_path(&outdir, "geojson", true)?;
                    match self.write_geojson(&geoshape, &path)? {
                        true => info!("  Wrote {}", path.display()),
                        false => info!("  Aborted GeoJSON export"),
                    }
                },
                FileType::Gpkg => {
                    let path = source.export_file_path(&outdir, "gpkg", true)?;
                    let layer_name = name
                        .to_owned()
                        .unwrap_or(self.geotype().to_string());
                    match self.write_geopackage(&geoshape, &path, &layer_name)? {
                        true => info!("  Wrote {}", path.display()),
                        false => info!("  Aborted GeoPackage export"),
                    }
                },
                FileType::Gpx => {
                    let path = source.export_file_path(&outdir, "gpx", true)?;
                    let device = source.device().as_str();
                    match self.write_gpx(&geoshape, &path, name.as_deref(), Some(device))? {
                        true => info!("  Wrote {}", path.display()),
                        false => info!("  Aborted GPX export"),
                    }
                },
                f => info!("(!) Exporting to {} is not suppported.", f.to_static_str()),
            }
        }
        Ok(())
    }

    fn write_kml(
        &self,
        geoshape: &GeoShape,
        path: &Path,
        name: Option<&str>,
    ) -> Result<bool, GeoElanError> {
        let kml = geoshape.kml(name, false);
        let kml_str = kml_to_string(&kml); // missing xml declaration for KmlDocument to string impl...?
        Ok(writefile(&kml_str.as_bytes(), &path, false)?)
    }

    fn write_geojson(
        &self,
        geoshape: &GeoShape,
        path: &Path,
    ) -> Result<bool, GeoElanError> {
        let geojson = geoshape.geojson(false);
        Ok(writefile(&geojson.to_string_pretty()?.as_bytes(), path, false)?)
    }

    fn write_geopackage(
        &self,
        geoshape: &GeoShape,
        path: &Path,
        layer_name: &str,
    ) -> Result<bool, GeoElanError> {
        let gpkg = geoshape.geopackage(layer_name)?;
        Ok(writefile(&gpkg.to_bytes()?, path, false)?)
    }

    fn write_gpx(
        &self,
        geoshape: &GeoShape,
        path: &Path,
        name: Option<&str>,
        source_device: Option<&str>,
    ) -> Result<bool, GeoElanError> {
        let gpx = geoshape.gpx(
            name,
            source_device
        );
        // no to string impl, no to bytes impl, only gpx write function...
        let write = if path.exists() {
            confirm(&format!("{} already exists. Overwrite?", path.display()))?
        } else {
            true
        };

        if write {
            match gpx_write(&gpx, &path, write) {
                Ok(_) => Ok(true),
                Err(err) => Err(err),
            }
        } else {
            Ok(false)
        }
    }

    fn export_csv_data_type(&self) -> Vec<DataType> {
        match self.export_csv.as_deref() {
            Some("acc" | "accelerometer") => vec![DataType::Accelerometer],
            Some("gyr" | "gyroscope") => vec![DataType::Gyroscope],
            Some("grv" | "gravity") => vec![DataType::Gravity],
            Some("imu") => vec![DataType::Accelerometer, DataType::Gyroscope, DataType::Gravity],
            Some("gps") => vec![DataType::Gps],
            Some("all") => vec![DataType::Accelerometer, DataType::Gyroscope, DataType::Gravity, DataType::Gps],
            _ => vec![],
        }
    }

    fn export_csv(&self, source_opt: Option<&mut Source>) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        let data_types = self.export_csv_data_type();
        for data_type in data_types.iter() {
            match data_type {
                DataType::Gps => self.export_gps_csv(Some(source))?,
                DataType::Accelerometer => self.export_imu_csv(Some(source), &ImuType::Accelerometer)?,
                DataType::Gyroscope => self.export_imu_csv(Some(source), &ImuType::Gyroscope)?,
                DataType::Gravity => self.export_imu_csv(Some(source), &ImuType::Gravity)?,
                _ => (),
            }
        }

        Ok(())
    }

    fn export_gps_csv(&self, source_opt: Option<&mut Source>) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        let geo = source.geo(
            self.satellite_lock_level,
            self.dilution_of_precision,
        )?;

        let mut csv_content = vec!["LATITUDE,LONGITUDE,ALTITUDE,MILLISECONDS,DATETIME".to_string()];
        geo
            .points()
            .iter()
            .for_each(|p| csv_content.push(format!("{:.6},{:.6},{},{},{}",
                p.latitude(),
                p.longitude(),
                p.altitude().unwrap_or_default(),
                p.timestamp().map(|t| t.whole_milliseconds().to_string()).unwrap_or("N/A".to_string()),
                p.datetime().map(|dt| dt.to_string()).unwrap_or("N/A".to_string())),
            ));

        let basedir = self.outdir()?;
        let csv_path = source.export_file_path(&basedir, "csv", true)?;
        let csv_path_suffixed = affix_file_name(&csv_path, None, Some("-GPS"), Some("csv"), None);

        match writefile(csv_content.join("\n").as_bytes(), &csv_path_suffixed, false) {
            Ok(true) => info!("[GPS] Wrote {}", csv_path_suffixed.display()),
            Ok(false) => info!("[GPS] Wrote {}", csv_path_suffixed.display()),
            Err(err) => error!("(!) Failed to export GPS CSV: {err}"),
        }

        Ok(())
    }

    fn export_imu_csv(
        &self,
        source_opt: Option<&mut Source>,
        imu_type: &ImuType,
    ) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        let (datatype, tag) = match imu_type {
            ImuType::Accelerometer => ("accelerometer", "ACC"),
            ImuType::Gyroscope => ("gyroscope", "GYR"),
            ImuType::Gravity =>  {
                if !source.device().is_gopro() {
                    info!("[GRV] Not a GoPro model skipping gravity vector");
                    return Ok(())
                }
                ("gravity vector", "GRV")
            },
            ImuType::AccelerometerMagnitude => ("accelerometer-magnitude", "ACC-MAG"),
            ImuType::GyroscopeMagnitude => ("gyroscope-magnitude", "GYR-MAG"),
            ImuType::GravityMagnitude =>  {
                if !source.device().is_gopro() {
                    info!("[GRV] Not a GoPro model skipping gravity vector");
                    return Ok(())
                }
                ("gravity vector-magnitude", "GRV-MAG")
            },
            ImuType::None => return Err(GeoElanError::NoInput),
        };
        info!("Exporting {datatype} data as CSV...");
        let imu = source.imu(&imu_type)?
            .downsample(self.downsample_factor.unwrap_or(1));

        let mut csv_content = vec!["X,Y,Z,MILLISECONDS".to_string()];
        imu.xyz_t()
            .for_each(|s| csv_content.push(format!("{},{},{},{}", s.0, s.1, s.2, s.3.whole_milliseconds())));

        let basedir = self.outdir()?;
        let csv_path = source.export_file_path(&basedir, "csv", true)?;
        let csv_path_suffixed = affix_file_name(&csv_path, None, Some(&format!("-{tag}")), Some("csv"), None);

        match writefile(csv_content.join("\n").as_bytes(), &csv_path_suffixed, false) {
            Ok(true) => info!("[{tag}] Wrote {}", csv_path_suffixed.display()),
            Ok(false) => info!("[{tag}] Wrote {}", csv_path_suffixed.display()),
            Err(err) => error!("(!) Failed to export {datatype} data: {err}"),
        }

        Ok(())
    }

    fn print_gps(&self, source_opt: Option<&mut Source>) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        // No pruning initially
        let mut geo = source.geo(
            None,
            None,
        )?;
        let org_len = geo.len();

        let mut pruned = 0;
        if self.satellite_lock_level.is_some() || self.dilution_of_precision.is_some() {
            pruned = geo.prune_mut(self.satellite_lock_level, self.dilution_of_precision);
        }

        for (i, point) in geo.iter_points().enumerate() {
            info!("[{:5}]\n Lat:   {} deg\n Lon:   {} deg\n Alt:   {} m\n Time:  {} ms\n Date:  {}\n Speed: {} m/s\n DOP:   {}\n Lock:  {}",
                i+1,
                point.latitude(),
                point.longitude(),
                point.altitude().unwrap_or_default(),
                point.timestamp().map(|t| t.whole_milliseconds()).unwrap_or_default(),
                point.datetime().map(|dt| dt.to_string()).unwrap_or("N/A".to_string()),
                point.speed2d().unwrap_or_default(),
                point.dilution_of_precision().unwrap_or_default(),
                point.satellite_lock_level().unwrap_or_default(),
            );
        }
        assert!(geo.len() + pruned == org_len);
        info!("Points:                {:5} points (total: {})", geo.len(), org_len);
        if source.device().is_gopro()
        && (self.satellite_lock_level.is_some() || self.dilution_of_precision.is_some()) {
            info!("Pruned:                 {pruned} points");
            info!("Satellite lock level:   {}", self.satellite_lock_level.unwrap_or_default());
            info!("Dilution of precision:  {}", self.dilution_of_precision.unwrap_or_default());
        };

        Ok(())
    }

    fn print_imu(&self, source_opt: Option<&mut Source>) -> Result<(), GeoElanError> {
        if let Some(imu) = self.print_imu.as_deref() {
            let source = match source_opt {
                Some(s) => s,
                None => &mut self.source()?,
            };
            let imu_type = ImuType::from(imu);
            if !source.device().is_gopro() && &imu_type == &ImuType::Gravity {
                info!("[GRV] Not a GoPro model, skipping gravity vector");
                return Ok(())
            };
            let imu = source.imu(&imu_type)?;
            let len = imu.len();

            for (i, sample) in imu.samples().enumerate() {
                info!("[{:8}] x: {:+3.3} | y: {:+3.3} | z: {:+3.3} | t: {} ms", i+1, sample.x(), sample.y(), sample.z(), sample.milliseconds())
            }
            info!("{len} {} samples", imu_type.to_string());
        } else {
            info!("[IMU] No IMU type specified.")
        }

        Ok(())
    }
}
