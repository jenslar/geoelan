use std::path::PathBuf;

use clap::{Args};
use geoelan_lib::{
    DataType,
    geo::GeoCluster,
    GeoElanError,
    Scope,
    Source,
    init_logging_info_clean
};
use log::info;

const ABOUT: &'static str = "Plot GoPro and insta360 data. Not all combinations are valid. For example, it is not possible to plot accelerometer change (IMU) over distance (GPS). Also, not all devices log every option available for X-axis. All plot axis options have a shorthand, use --help to see these.

X-axis options:
- count                    Sample count (default)
- time-seconds             Time of recording session in seconds
- distance                 GPS travel distance/displacement

Y-axis options
- accelerometer            GoPro, insta360
- accelerometer-magnitude  GoPro, insta360
- gyroscope                GoPro, insta360
- gyroscope-magnitude      GoPro, insta360
- gravity                  GoPro (direction of gravity)
- gravity-magnitude        GoPro (Gravity Vector)
- latitude                 GoPro, insta360 with GPS remote
- longitude                GoPro, insta360 with GPS remote
- altitude                 GoPro, insta360 with GPS remote
- speed2d                  GoPro, insta360 with GPS remote
- speed3d                  GoPro (scalar only)
- dilution-of-precision    GoPro (ideally < 5)
- satellite-lock-level     GoPro (2D, 3D satellite lock)
";

#[derive(Args, Debug, Clone)]
#[command(
    name = "plot",
    about = ABOUT,
    term_width = 80,
)]
pub struct Plot {
    // GENERAL OPTIONS

    #[arg(
        help = "Unaltered GoPro/insta360 MP4 file.",
        long, short,
    )]
    source_path: PathBuf,

    #[arg(
        help = "Input dir for locating files.",
        long, short,
    )]
    pub indir: Option<PathBuf>,

    // #[arg(
    //     help = "Output dir for resulting files.",
    //     long, short,
    // )]
    // pub outdir: PathBuf,

    #[arg(
        help = "Locate and plot combined data for all clips in a recording session.",
        short = 's', long = "session",
    )]
    pub session: bool,

    #[arg(
        help = "Export dir for HTML, PNG, SVG, and optional CSV-file.",
        long, short,
    )]
    pub outdir: Option<PathBuf>,

    // static image export temporarily removed
    // plotly changed to requiring e.g. chrome to be installed
    // to generated this
    // #[arg(
    //     help = "Width in pixels for exported plot.",
    //     long, short,
    //     default_value = "1920",
    // )]
    // pub export_width: usize,

    // static image export temporarily removed
    // plotly changed to requiring e.g. chrome to be installed
    // to generated this
    // #[arg(
    //     help = "Height in pixels for exported plot.",
    //     long, short,
    //     default_value = "1440",
    // )]
    // pub export_height: usize,

    #[arg(
        help = "Data to plot on Y-axis.",
        long = "y-axis", short = 'y',
        value_parser = [
            // Sensors
            "acc", "accelerometer", // GoPro, VIRB, insta360
            "acc-mag", "accelerometer-mag", "accelerometer-magnitude", // GoPro, VIRB, insta360
            "gyr", "gyroscope", // GoPro, VIRB, insta360
            "gyr-mag", "gyroscope-mag", "gyroscope-magnitude", // GoPro, VIRB, insta360
            "grv", "gravity", // GoPro (Gravity Vector)
            "grv-mag", "gravity-mag", "gravity-magnitude", // GoPro (Gravity Vector)
            // "bar", "barometer", // VIRB
            // "mag", "magnetometer", // VIRB, some GoPro models (Fusion only?)

            // GPS
            "lat", "latitude",
            "lon", "longitude",
            "alt", "altitude",
            "s2d", "speed2d",
            "s3d", "speed3d",
            "dop", "dilution-of-precision", // GoPro dilution of precision, GoPro 11 and later
            "lock", "satellite-lock-level", // GoPro satellite lock level/GPS fix, 2D or 3D lock etc
        ]
    )]
    pub y_axis: String,

    #[arg(
        help = "Data to plot on X-axis.",
        long = "x-axis", short = 'x',
        value_parser = [
            "c", "count",           // Sample count (default)
            "t", "time-seconds",    // Time of recording session in seconds
            "d", "dst", "distance", // GPS travel distance/displacement
        ],
        default_value = "count",
    )]
    pub x_axis: String,

    #[arg(
        // NOTE: report no of pruned points
        help = "[GOPRO] Filter: Min GPS satellite lock level. 0 = No lock, 2 = 2D lock, 3 = 3D lock.",
        long = "satellite-lock-level",
        visible_alias = "lock",
        conflicts_with_all = ["fit", "uuid"],
    )]
    pub satellite_lock_level: Option<u32>,

    #[arg(
        // NOTE: report no of pruned points
        help = "[GOPRO] Filter: Max GPS dilution of precision threshold (ideally < 5.0).",
        long = "dilution-of-precision",
        visible_alias = "dop",
        conflicts_with_all = ["fit", "uuid"],
    )]
    pub dilution_of_precision: Option<f64>,

    #[arg(
        help = "Downsample factor for IMU data.",
        short = 'd', long = "downsample",
        default_value = "10",
        value_name = "DOWNSAMPLE-FACTOR",
    )]
    imu_downsample_factor: usize,

    // VIRB OPTIONS temporarily removed
    // #[arg(
    //     help = "Garmin FIT-file.",
    //     short = 'f', long = "fit",
    //     required_unless_present = "gpmf",
    // )]
    // garmin_fit: Option<PathBuf>,
}

impl Plot {
    pub fn run(&self) -> Result<(), GeoElanError> {
        init_logging_info_clean();

        let mut source = self.source()?;
        info!("\n┌─ Files ───");
        // info!("│ Located the following files:");
        for (i, path) in source.paths().iter().enumerate() {
            info!("│ {:2}. {}", i+1, path.display())
        }
        info!("├─ Summary ─");
        info!("│ Device:        {}", source.device().to_string());
        info!("│ Resolution:    {}x{}", source.width(), source.height());
        info!("│ Creation time: {}", source.creation_time.to_string());
        info!("│ Duration:      {}min {}s", source.duration.whole_minutes().to_string(), source.duration.subsec_milliseconds() as f64 / 1000.);
        info!("└───────────");
        let plot = self.generate_plot(&mut source)?;

        if self.outdir.is_some() {
            let basename = source.basename()
                .ok_or(GeoElanError::BaseNameError)?;
            let html = self.outfile(&basename, "html")
                .ok_or(GeoElanError::DerivePathError)?;
            // Skipping raster/vector images for now since
            // a recenct change in plotly-rs
            // requires Chrome or Firefox to be installed
            // let png = self.outfile(&basename, "png")
            //     .ok_or(GeoElanError::DerivePathError)?;
            // let svg = self.outfile(&basename, "svg")
            //     .ok_or(GeoElanError::DerivePathError)?;

            plot.write_html(&html);
            info!("Wrote {}", html.display());
        } else {
            plot.show();
        }

        Ok(())
    }

    pub fn source(&self) -> Result<Source, GeoElanError> {
        let source = Source::new(&self.source_path, self.indir.as_deref(), &self.scope())?;
        Ok(source)
    }

    pub fn outfile(&self, basename: &str, extension: &str) -> Option<PathBuf> {
        self.outdir.as_deref()
            .map(|dir| dir.join(basename).with_extension(extension))
    }

    pub fn scope(&self) -> Scope {
        match self.session {
            true => Scope::Session,
            false => Scope::File,
        }
    }

    pub fn x_axis(&self) -> DataType {
        DataType::from(self.x_axis.as_str()).plot_x_axis()
    }

    pub fn y_axis(&self) -> DataType {
        DataType::from(self.y_axis.as_str()).plot_y_axis()
    }

    pub fn compile(
        &self,
        source: &mut Source,
        imu_downsample_factor: usize,
    ) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>), GeoElanError> {
        match self.y_axis().plot_y_axis() {
            DataType::Accelerometer
            | DataType::AccelerometerMagnitude
            | DataType::Gyroscope
            | DataType::GyroscopeMagnitude
            | DataType::Gravity
            | DataType::GravityMagnitude => self.imu(source, Some(imu_downsample_factor)),
            DataType::Latitude => {
                let (lat, x_axis_values) = self.latitude(source)?;
                Ok((lat, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::Longitude => {
                let (lon, x_axis_values) = self.longitude(source)?;
                Ok((lon, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::Altitude => {
                let (alt, x_axis_values) = self.altitude(source)?;
                Ok((alt, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::Speed2d => {
                let (sp2d, x_axis_values) = self.speed2d(source)?;
                Ok((sp2d, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::Speed3d => {
                let (sp3d, x_axis_values) = self.speed3d(source)?;
                Ok((sp3d, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::DilutionOfPrecision => {
                let (dop, x_axis_values) = self.dilution_of_precision(source)?;
                Ok((dop, Vec::new(), Vec::new(), x_axis_values))
            },
            DataType::SatelliteLockLevel => {
                let (lock, x_axis_values) = self.satellite_lock_level(source)?;
                Ok((lock, Vec::new(), Vec::new(), x_axis_values))
            },
            _ => return Err(GeoElanError::PlotDataTypeNotSpecified),
        }
    }

    pub fn geo(&self, source: &mut Source) -> Result<GeoCluster, GeoElanError> {
        source
            .geo(self.satellite_lock_level, self.dilution_of_precision)
    }

    /// Returns IMU data, if any of the valid IMU
    /// choices were specified, otherwise nothing.
    pub fn imu(
        &self,
        source: &mut Source,
        downsample_factor: Option<usize>,
    ) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>), GeoElanError> {
        let downsample = downsample_factor.unwrap_or(1);
        match self.x_axis().plot_x_axis() {
            DataType::Count => {
                let imu_type = &self.y_axis().as_imu_type();
                let imu = source
                    .imu(&imu_type)?
                    .downsample(downsample); // Full IMU sample data = 350MB html files for 90mins X4, X5 video...
                let (imu_x, imu_y, imu_z): (Vec<f64>, Vec<f64>, Vec<f64>) = match imu_type.is_magnitude() {
                    true => (imu.magnitude().collect(), Vec::new(), Vec::new()),
                    false => imu.xyz().collect(),
                };
                let count: Vec<f64> = (0..imu.len())
                    .into_iter()
                    .map(|i| (i+1) as f64)
                    .collect();
                Ok((imu_x, imu_y, imu_z, count))
            },
            DataType::TimestampSeconds => {
                let imu_type = &self.y_axis().as_imu_type();
                let imu = source
                    .imu(&imu_type)?
                    .downsample(downsample); // Full IMU sample data = 350MB html files for 90mins X4, X5 video...
                let (imu_x, imu_y, imu_z, t): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = match imu_type.is_magnitude() {
                    true => {
                        let (x, t) = imu
                            .magnitude_t()
                            .map(|(x, t)| (x, t.as_seconds_f64()))
                            .collect();
                        (x, Vec::new(), Vec::new(), t)
                    },
                    false => imu
                        .xyz_t()
                        .map(|(x, y, z, t)| (x, y, z, t.as_seconds_f64()))
                        .collect(),
                };
                Ok((imu_x, imu_y, imu_z, t))
            },
            DataType::Distance => Err(GeoElanError::PlotInvalidCombination(
                self.x_axis().as_str().to_string(),
                self.y_axis().as_str().to_string()
            )),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns a `Vec<(X_LATITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn latitude(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        match self.x_axis() {
            DataType::Count => Ok(self.geo(source)?
                .latitude()
                .enumerate().map(|(i, lat)| (lat, (i + 1) as f64))
                .unzip()
            ),
            DataType::TimestampSeconds => self.geo(source)?
                .latitude_t()
                .map(|(lat, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lat, dur.as_seconds_f64()))
                })
                .collect(), // why does collect work here? no try_unzip found
            DataType::Distance => Ok(self.geo(source)?
                .latitude_d()
                .unzip()
            ),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns a `Vec<(X_LONGITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn longitude(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        match self.x_axis() {
            DataType::Count => Ok(self.geo(source)?
                .longitude()
                .enumerate().map(|(i, lat)| (lat, (i + 1) as f64))
                .unzip()
            ),
            DataType::TimestampSeconds => self.geo(source)?
                .longitude_t()
                .map(|(lon, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lon, dur.as_seconds_f64()))
                })
                .collect(), // why does collect work here? no try_unzip found
            DataType::Distance => Ok(self.geo(source)?
                .longitude_d()
                .unzip()),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns a `Vec<(X_LONGITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn altitude(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        match self.x_axis() {
            DataType::Count => Ok(self.geo(source)?
                .altitude()
                .enumerate()
                .map(|(i, alt)| (alt.unwrap_or_default(), (i + 1) as f64))
                .unzip()
            ),
            DataType::TimestampSeconds => self.geo(source)?
                .altitude_t()
                .map(|(altitude, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((altitude.unwrap_or_default(), dur.as_seconds_f64()))
                })
                .collect(), // why does collect work here? no try_unzip found
            DataType::Distance => Ok(self.geo(source)?
                .altitude_d()
                .map(|(altitude, d)| {
                    (altitude.unwrap_or_default(), d)
                })
                .unzip(), // why does collect work here? no try_unzip found
            ),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns `(Vec<X_SPEED2D, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn speed2d(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        match self.x_axis() {
            DataType::Count => self.geo(source)?
                .speed2d()
                .enumerate()
                .map(|(i, sp2d)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    let idx = (i + 1) as f64;
                    Ok((s, idx))
                })
                .collect(),
            DataType::TimestampSeconds => self.geo(source)?
                .speed2d_t()
                .map(|(sp2d, t)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((s, dur.as_seconds_f64()))
                })
                .collect(),
            DataType::Distance => self.geo(source)?
                .speed2d_d()
                .map(|(sp2d, d)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    Ok((s, d))
                })
                .collect(),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns `(Vec<X_SPEED2D, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn speed3d(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        match self.x_axis() {
            DataType::Count => self.geo(source)?
                .speed3d()
                .enumerate()
                .map(|(i, sp3d)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    let idx = (i + 1) as f64;
                    Ok((s, idx))
                })
                .collect(),
            DataType::TimestampSeconds => self.geo(source)?
                .speed3d_t()
                .map(|(sp3d, t)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((s, dur.as_seconds_f64()))
                })
                .collect(),
            DataType::Distance => self.geo(source)?
                .speed3d_d()
                .map(|(sp3d, d)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    Ok((s, d))
                })
                .collect(),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns `(Vec<X_LOCK_LEVEL, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn satellite_lock_level(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        if !source.device().is_gopro() {
            return Err(GeoElanError::DataTypeUnavailableFordevice(
                DataType::SatelliteLockLevel,
                source.device().to_owned()
            ))
        }
        match self.x_axis() {
            DataType::Count => self.geo(source)?
                .satellite_lock_level()
                .enumerate()
                .map(|(i, l)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    Ok((lock.as_f64(), (i + 1) as f64))
                })
                .collect(),
            DataType::TimestampSeconds => self.geo(source)?
                .satellite_lock_level_t()
                .map(|(l, t)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lock.as_f64(), dur.as_seconds_f64()))
                })
                .collect(), // why does collect work here? no try_unzip found
            DataType::Distance => self.geo(source)?
                .satellite_lock_level_d()
                .map(|(l, d)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    Ok((lock.as_f64(), d))
                })
                .collect(),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    /// Returns `(Vec<X_LOCK_LEVEL, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn dilution_of_precision(&self, source: &mut Source) -> Result<(Vec<f64>, Vec<f64>), GeoElanError> {
        if !source.device().is_gopro() {
            return Err(GeoElanError::DataTypeUnavailableFordevice(
                DataType::DilutionOfPrecision,
                source.device().to_owned()
            ))
        }
        match self.x_axis() {
            DataType::Count => self.geo(source)?
                .dilution_of_precision()
                .enumerate()
                .map(|(i, d)| {
                    let dop = d.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    Ok((dop, (i + 1) as f64))
                })
                .collect(),
            DataType::TimestampSeconds => self.geo(source)?
                .dilution_of_precision_t()
                .map(|(d, t)| {
                    let dop = d.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((dop, dur.as_seconds_f64()))
                })
                .collect(), // why does collect work here? no try_unzip found
            DataType::Distance => self.geo(source)?
                .dilution_of_precision_d()
                .map(|(dp, d)| {
                    let dop = dp.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    Ok((dop, d))
                })
                .collect(),
            _ => Err(GeoElanError::PlotDataTypeNotSpecified)
        }
    }

    pub fn generate_plot(&self, source: &mut Source) -> Result<plotly::Plot, GeoElanError>  {
        let y_axis = self.y_axis().plot_y_axis();
        let x_axis = self.x_axis().plot_x_axis();

        info!("Compiling plot:");
        info!("  X-axis: {}", x_axis.as_str());
        info!("  Y-axis: {}", y_axis.as_str());

        let mut plot = plotly::Plot::new();
        // let mut layout = plotly::Layout::new()
        let layout = plotly::Layout::new()
            .height(800)
            .x_axis(
                plotly::layout::Axis::new()
                    .title(x_axis.plot_label())
                    .grid_color(plotly::color::Rgb::new(255,255,255)),
            )
            .y_axis(
                plotly::layout::Axis::new()
                    .title(y_axis.plot_label())
                    .grid_color(plotly::color::Rgb::new(255,255,255)),
            )
            .plot_background_color(plotly::color::Rgb::new(229, 229, 229))
            .hover_mode(plotly::layout::HoverMode::XUnified);
            // .title(self.y_axis().quantifier());
            // TODO add static line for DOP limit around 5 on y axis

        plot.set_layout(layout);

        let (y_axis_x, y_axis_y, y_axis_z, x_axis) = self.compile(source, self.imu_downsample_factor)?;
        let traces = vec![
            plotly::Scatter::new(x_axis.to_owned(), y_axis_x)
                .name("X")
                .text(y_axis.units_long().unwrap_or_default()),
            plotly::Scatter::new(x_axis.to_owned(), y_axis_y)
                .name("Y")
                .text(y_axis.units_long().unwrap_or_default()),
            plotly::Scatter::new(x_axis.to_owned(), y_axis_z)
                .name("Z")
                .text(y_axis.units_long().unwrap_or_default()),
        ];

        for trace in traces.into_iter() {
            plot.add_trace(trace);
        }

        Ok(plot)
    }
}
