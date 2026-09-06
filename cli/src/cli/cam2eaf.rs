use std::path::{Path, PathBuf};
use geoelan_lib::{
    GeoElanError, Scope, Source, cam2eaf_single, confirm, geo::{GeoShape, GeoType, gpx_write, kml_to_string}, gps_lock_level_valid, init_logging_info_clean, writefile
};

use clap::{Args, builder::ArgPredicate};
use log::info;

#[derive(Args, Debug, Clone)]
#[command(
    name = "cam2eaf",
    about = "Generates an ELAN-file from GoPro/insta360 footage, optionally with coordinates as an tier and IMU as timeseries. Requires FFmpeg for joining clips.",
    term_width = 80,
)]
pub struct Cam2eaf {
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
        help = "Output directory for resulting files.",
        long, short,
        value_name = "DIR"
    )]
    pub outdir: PathBuf,

    /// Default to locating all clips in the recording session.
    #[arg(
        help = "Do not locate remaining clips in session, consider only the single, specifed clip.",
        long,
    )]
    pub single: bool,

    #[arg(
        help = "Custom FFmpeg path. Expected to be in PATH if not specified.",
        long,
        default_value = if cfg!(windows) {"ffmpeg.exe"} else {"ffmpeg"}
    )]
    pub ffmpeg: PathBuf,

    #[arg(
        help = "Insert IMU data as timeseries in the resulting ELAN-file. Downsampled by a factor of 20.",
        long, conflicts_with_all =[
            "imu", "imu-full",
            "accelerometer", "accelerometer-full",
            "gyroscope", "gyroscope-full",
        ],
    )]
    pub imu: bool,

    #[arg(
        help = "Insert full resolution IMU data as timeseries in the resulting ELAN-file.",
        long, conflicts_with = "imu",
    )]
    pub imu_full: bool,

    #[arg(
        help = "Insert accelerometer data as timeseries in the resulting ELAN-file. Downsampled by a factor of 20.",
        long, conflicts_with_all = ["imu", "imu-full"],
    )]
    pub accelerometer: bool,

    #[arg(
        help = "Insert full resolution accelerometer data as timeseries in the resulting ELAN-file.",
        long, conflicts_with_all = ["imu", "imu-full"],
    )]
    pub accelerometer_full: bool,

    #[arg(
        help = "Insert gyroscope data as timeseries in the resulting ELAN-file. Downsampled by a factor of 20.",
        long, conflicts_with_all = ["imu", "imu-full"],
    )]
    pub gyroscope: bool,

    #[arg(
        help = "Insert full resolution gyroscope data as timeseries in the resulting ELAN-file.",
        long, conflicts_with_all = ["imu", "imu-full"],
    )]
    pub gyroscope_full: bool,

    #[arg(
        help = "Insert GPS log as a tier, and for GoPro also timeseries, in the resulting ELAN-file. Downsampled by a factor of 10.",
        long, conflicts_with = "geo-full",
    )]
    pub geo: bool,

    #[arg(
        help = "Insert full resolution GPS log as a tier in the resulting ELAN-file.",
        long, conflicts_with = "geo",
    )]
    pub geo_full: bool,

    #[arg(
        help = "[GOPRO | GPS] Satellite lock level, 0, 2, 3 (No lock, 2D, 3D). Lower limit. Ideally 3.",
        long = "satellite-lock-level",
        visible_alias = "lock",
        default_value_if(
            "optimal_gps",
            ArgPredicate::IsPresent, "3"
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
            ArgPredicate::IsPresent, "5.0"
        ),
    )]
    dilution_of_precision: Option<f64>,

    #[arg(
        help = "[GOPRO | GPS] Set satellite lock level to 3D lock and dilution of precision to 5.0.",
        long,
        visible_alias = "opt",
    )]
    optimal_gps:bool,

    // VIRB options, temprarily removed

    // #[arg(
    //     help = "[VIRB] FIT-file for locating clips.",
    //     short, long,
    //     conflicts_with_all = ["video", "uuid", "verify", "gpsdop", "gpslock", "batch"],
    //     required_unless_present_any = ["video", "uuid", "batch"],
    // )]
    // pub fit: Option<PathBuf>,

    // #[arg(
    //     help = "[VIRB] UUID for locating clips.",
    //     short, long,
    //     conflicts_with_all = ["video", "fit", "verify", "gpsdop", "gpslock", "batch"],
    //     required_unless_present_any = ["video", "fit", "batch"],
    // )]
    // pub uuid: Option<PathBuf>,
}

impl Cam2eaf {
    pub fn run(&self) -> Result<(), GeoElanError> {
        init_logging_info_clean();

        self.run_single(None)
    }

    /// Run cam2eaf for single session or file.
    /// Set up this way to (possibly) introduce batching in a future release,
    /// where `Source` is compiled from each located recording session.
    pub fn run_single(
        &self,
        source_opt: Option<&mut Source>,
    ) -> Result<(), GeoElanError> {
        let source = match source_opt {
            Some(s) => s,
            None => &mut self.source()?,
        };
        let has_gps = source.has_geo()?;
        info!("┌─ Summary ─");
        info!("│ Source file: {}", source.source().display());
        info!("│ Device:      {}", source.device());
        info!("│ Resolution:  {}x{}{}",
            source.width(),
            source.height(),
            if source.device().is_insta() && source.session().is_high_res() {" (for each camera module)"} else {""}
        );
        info!("│ Duration:    {}min {}s", source.duration.whole_minutes().to_string(), source.duration.subsec_milliseconds() as f64 / 1000.);
        info!("│ GPS:         {}", has_gps);
        match self.scope() {
            Scope::Session => info!("├─ Located the following clips"),
            Scope::File => info!("├─ Considering the following clip"),
            Scope::None => {
                info!("Can not derive clips in session. Possibly due to unsupported device. Exiting.");
                return Ok(())
            },
        }
        for (i, path) in source.paths().iter().enumerate() {
            info!("│ {:2}. {}", i+1, path.display());
        }
        info!("└───");

        // create eaf, join and link media, insert geo, imu
        info!("── ELAN export ──");
        cam2eaf_single(
            source,
            Some(self.outdir()),
            Some(&self.ffmpeg),
            self.geo || self.geo_full,
            self.satellite_lock_level,
            self.dilution_of_precision,
            self.downsample_factor_geo(),
            self.imu || self.accelerometer || self.accelerometer_full,
            self.imu || self.gyroscope || self.gyroscope_full,
            self.downsample_factor_imu(),
        )?;

        if has_gps {
            info!("── Geo data export ──");
            // Generate geoshapt to avoid reading from disk over and over
            let geoshape = self.geoshape(Some(source))?;
            let name = source.basename();
            // KML
            let kml_path = source.export_file_path(self.outdir(), "kml", true)?;
            match self.write_kml(&geoshape, &kml_path, name.as_deref())? {
                true => info!("  Wrote {}", kml_path.display()),
                false => info!("  Aborted KML export"),
            }

            // GeoJSON
            let geojson_path = source.export_file_path(self.outdir(), "geojson", true)?;
            match self.write_geojson(&geoshape, &geojson_path)? {
                true => info!("  Wrote {}", geojson_path.display()),
                false => info!("  Aborted GeoJSON export"),
            }

            // GeoPackage
            let gpkg_path = source.export_file_path(self.outdir(), "gpkg", true)?;
            let gpkg_layer_name = name
                .to_owned()
                .unwrap_or(geoshape.geotype().to_string());
            match self.write_geopackage(&geoshape, &gpkg_path, &gpkg_layer_name)? {
                true => info!("  Wrote {}", gpkg_path.display()),
                false => info!("  Aborted GeoPackage export"),
            }

            // GPX
            let gpx_path = source.export_file_path(self.outdir(), "gpx", true)?;
            let device = source.device().as_str();
            match self.write_gpx(&geoshape, &gpx_path, name.as_deref(), Some(device))? {
                true => info!("  Wrote {}", gpx_path.display()),
                false => info!("  Aborted GPX export"),
            }
        }

        Ok(())
    }

    fn downsample_factor_geo(&self) -> Option<usize> {
        if self.geo {
            Some(10)
        } else {
            None
        }
    }

    fn downsample_factor_imu(&self) -> Option<usize> {
        if self.imu {
            Some(20)
        } else {
            // don't downsample if imu-full (or no IMU) is set
            None
        }
    }

    pub fn source(&self) -> Result<Source, GeoElanError> {
        Source::new(&self.source_path, self.indir.as_deref(), &self.scope())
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
            Some(&GeoType::Point),
            self.satellite_lock_level,
            self.dilution_of_precision,
            self.downsample_factor_geo()
        )
    }

    pub fn scope(&self) -> Scope {
        match self.single {
            true => Scope::File,
            false => Scope::Session,
        }
    }

    pub fn outdir(&self) -> &Path {
        self.outdir.as_path()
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
}
