use std::{fs::File, io::Write, path::{Path, PathBuf}};

use egui_plot::PlotPoint;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

use crate::{DataType, GeoElanError, Source, affix_file_name};

#[derive(Debug)]
pub struct GeoElanPlot {
    pub x_axis_type: DataType,
    pub y_axis_type: DataType,
    // pub x_axis_x: Vec<f64>,
    // pub x_axis_y: Vec<f64>,
    // pub x_axis_z: Vec<f64>,
    // pub y_axis: Vec<f64>,
    pub x_axis: Vec<f64>,
    pub y_axis_x: Vec<f64>,
    pub y_axis_y: Vec<f64>,
    pub y_axis_z: Vec<f64>,
    pub plot_points: (Vec<PlotPoint>, Vec<PlotPoint>, Vec<PlotPoint>)
}

impl Default for GeoElanPlot {
    fn default() -> Self {
        Self {
            x_axis_type: DataType::Count,
            y_axis_type: DataType::None,
            x_axis: Default::default(),
            y_axis_x: Default::default(),
            y_axis_y: Default::default(),
            y_axis_z: Default::default(),
            plot_points: Default::default(),
        }
    }
}

impl GeoElanPlot {
    pub fn new(
        source: &mut Source,
        x_axis_type: &DataType,
        y_axis_type: &DataType,
        downsample_factor_imu: Option<usize>,
        add_plot_points: bool
    ) -> Result<Self, GeoElanError> {
        let x_type = x_axis_type.plot_x_axis(); // defults to count
        let y_type = y_axis_type.plot_y_axis();
        match y_axis_type {
            DataType::Accelerometer
            | DataType::AccelerometerMagnitude
            | DataType::Gyroscope
            | DataType::GyroscopeMagnitude
            | DataType::Gravity
            | DataType::GravityMagnitude => Self::imu(source, &x_type, &y_type, downsample_factor_imu, add_plot_points),
            DataType::Latitude => Self::latitude(source, &x_type, add_plot_points),
            DataType::Longitude => Self::longitude(source, &x_type, add_plot_points),
            DataType::Altitude => Self::altitude(source, &x_type, add_plot_points),
            DataType::Speed2d => Self::speed2d(source, &x_type, add_plot_points),
            DataType::Speed3d => Self::speed3d(source, &x_type, add_plot_points),
            DataType::DilutionOfPrecision => Self::dilution_of_precision(source, &x_type, add_plot_points),
            DataType::SatelliteLockLevel => Self::satellite_lock_level(source, &x_type, add_plot_points),
            DataType::None => Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => Err(GeoElanError::PlotInvalidYAxisType(y_type.as_str().to_owned()))
        }
    }

    pub fn x_is_empty(&self) -> bool {
        self.y_axis_x.is_empty()
    }

    pub fn y_is_empty(&self) -> bool {
        self.y_axis_y.is_empty()
    }

    pub fn z_is_empty(&self) -> bool {
        self.y_axis_z.is_empty()
    }

    pub fn gui_plot_points(&self) -> (Vec<PlotPoint>, Vec<PlotPoint>, Vec<PlotPoint>) {
        let x: Vec<PlotPoint> = self.y_axis_x
            .par_iter()
            .zip(&self.x_axis)
            .map(|(y, x)| PlotPoint::new(*x, *y))
            .collect();
        let y: Vec<PlotPoint> = self.y_axis_y
            .par_iter()
            .zip(&self.x_axis)
            .map(|(y, x)| PlotPoint::new(*x, *y))
            .collect();
        let z: Vec<PlotPoint> = self.y_axis_z
            .par_iter()
            .zip(&self.x_axis)
            .map(|(y, x)| PlotPoint::new(*x, *y))
            .collect();
        (x, y, z)
    }

    pub fn gui_plot_points_mut(&mut self) {
        self.plot_points = self.gui_plot_points();
    }

    pub fn with_gui_plot_points(self) -> GeoElanPlot {
        Self {
            plot_points: self.gui_plot_points(),
            ..self
        }
    }

    /// egui_plot X-axis plot points
    pub fn plotpoints_x(&self) -> &[PlotPoint] {
        self.plot_points.0.as_slice()
    }

    /// egui_plot Y-axis plot points
    pub fn plotpoints_y(&self) -> &[PlotPoint] {
        self.plot_points.1.as_slice()
    }

    /// egui_plot Z-axis plot points
    pub fn plotpoints_z(&self) -> &[PlotPoint] {
        self.plot_points.2.as_slice()
    }

    /// Returns IMU data, if any of the valid IMU
    /// choices were specified, otherwise nothing.
    pub fn imu(
        source: &mut Source,
        x_axis_type: &DataType,
        y_axis_type: &DataType,
        downsample_factor: Option<usize>,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let downsample = downsample_factor.unwrap_or(1);
        let (x, y, z, value) = match &x_axis_type.plot_x_axis() {
            DataType::Count => {
                let imu_type = y_axis_type.as_imu_type();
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
                (imu_x, imu_y, imu_z, count)
            },
            DataType::TimestampSeconds => {
                let imu_type = y_axis_type.as_imu_type();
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
                (imu_x, imu_y, imu_z, t)
            },
            DataType::Distance => return Err(GeoElanError::PlotInvalidCombination(
                x_axis_type.as_str().to_string(),
                y_axis_type.as_str().to_string()
            )),
            _ => return Err(GeoElanError::PlotDataTypeNotSpecified)
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: *y_axis_type,
            x_axis: value,
            y_axis_x: x,
            y_axis_y: y,
            y_axis_z: z,
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns a `Vec<(X_LATITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn latitude(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .latitude()
                .enumerate().map(|(i, lat)| (lat, (i + 1) as f64))
                .collect::<(Vec<f64>, Vec<f64>)>(),
            DataType::TimestampSeconds => source.geo(None, None)?
                .latitude_t()
                .map(|(lat, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lat, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?, // why does collect work here? no try_unzip found
            DataType::Distance => source.geo(None, None)?
                .latitude_d()
                .collect::<(Vec<f64>, Vec<f64>)>(),
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Latitude,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns a `Vec<(X_LONGITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn longitude(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .longitude()
                .enumerate().map(|(i, lon)| (lon, (i + 1) as f64))
                .collect::<(Vec<f64>, Vec<f64>)>(),
            DataType::TimestampSeconds => source.geo(None, None)?
                .longitude_t()
                .map(|(lon, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lon, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?, // why does collect work here? no try_unzip found
            DataType::Distance => source.geo(None, None)?
                .longitude_d()
                .collect::<(Vec<f64>, Vec<f64>)>(),
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Longitude,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns a `Vec<(X_LONGITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn altitude(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .altitude()
                .enumerate()
                .map(|(i, altitude)| {
                    let a = altitude.ok_or(GeoElanError::DataTypeUnavailable(DataType::Altitude))?;
                    Ok((a, (i + 1) as f64))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::TimestampSeconds => source.geo(None, None)?
                .altitude_t()
                .map(|(altitude, duration)| {
                    let a = altitude.ok_or(GeoElanError::DataTypeUnavailable(DataType::Altitude))?;
                    let dur = duration.ok_or(GeoElanError::MissingDuration)?;
                    Ok((a, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::Distance => source.geo(None, None)?
                .altitude_d()
                .map(|(altitude, distance)| {
                    let a = altitude.ok_or(GeoElanError::DataTypeUnavailable(DataType::Altitude))?;
                    Ok((a, distance))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Altitude,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns a `Vec<(X_LONGITUDE, Y_COUNT-TIME_SEC-DISTANCE)>`.
    pub fn altitude_old(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .altitude()
                .enumerate()
                .map(|(i, alt)| (alt.unwrap_or_default(), (i + 1) as f64))
                .unzip(),
            DataType::TimestampSeconds => source.geo(None, None)?
                .altitude_t()
                .map(|(alt, t)| {
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((alt.unwrap_or_default(), dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?, // why does collect work here? no try_unzip found
            DataType::Distance => source.geo(None, None)?
                .altitude_d()
                .map(|(altitude, d)| (altitude.unwrap_or_default(), d))
                .unzip(),
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Altitude,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns `(Vec<X_SPEED2D, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn speed2d(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .speed2d()
                .enumerate()
                .map(|(i, sp2d)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    let idx = (i + 1) as f64;
                    Ok((s, idx))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::TimestampSeconds => source.geo(None, None)?
                .speed2d_t()
                .map(|(sp2d, t)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((s, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::Distance => source.geo(None, None)?
                .speed2d_d()
                .map(|(sp2d, d)| {
                    let s = sp2d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed2d))?;
                    Ok((s, d))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Speed2d,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }
    /// Returns `(Vec<X_SPEED3D, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn speed3d(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .speed3d()
                .enumerate()
                .map(|(i, sp3d)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    let idx = (i + 1) as f64;
                    Ok((s, idx))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::TimestampSeconds => source.geo(None, None)?
                .speed3d_t()
                .map(|(sp3d, t)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((s, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::Distance => source.geo(None, None)?
                .speed2d_d()
                .map(|(sp3d, d)| {
                    let s = sp3d.ok_or(GeoElanError::DataTypeUnavailable(DataType::Speed3d))?;
                    Ok((s, d))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::Speed3d,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns `(Vec<X_LOCK_LEVEL, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn satellite_lock_level(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        if !source.device().is_gopro() {
            return Err(GeoElanError::DataTypeUnavailableFordevice(
                DataType::SatelliteLockLevel,
                source.device().to_owned()
            ))
        }
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .satellite_lock_level()
                .enumerate()
                .map(|(i, l)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    Ok((lock.as_f64(), (i + 1) as f64))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::TimestampSeconds => source.geo(None, None)?
                .satellite_lock_level_t()
                .map(|(l, t)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((lock.as_f64(), dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::Distance => source.geo(None, None)?
                .satellite_lock_level_d()
                .map(|(l, d)| {
                    let lock = l.ok_or(GeoElanError::DataTypeUnavailable(DataType::SatelliteLockLevel))?;
                    Ok((lock.as_f64(), d))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::SatelliteLockLevel,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    /// Returns `(Vec<X_DOP, Vec<Y_COUNT-TIME_SEC-DISTANCE>)`.
    pub fn dilution_of_precision(
        source: &mut Source,
        x_axis_type: &DataType,
        add_plot_points: bool,
    ) -> Result<Self, GeoElanError> {
        if !source.device().is_gopro() {
            return Err(GeoElanError::DataTypeUnavailableFordevice(
                DataType::DilutionOfPrecision,
                source.device().to_owned()
            ))
        }
        let (y_x, value): (Vec<f64>, Vec<f64>) = match x_axis_type {
            DataType::Count => source.geo(None, None)?
                .dilution_of_precision()
                .enumerate()
                .map(|(i, d)| {
                    let dop = d.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    Ok((dop, (i + 1) as f64))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::TimestampSeconds => source.geo(None, None)?
                .dilution_of_precision_t()
                .map(|(d, t)| {
                    let dop = d.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    let dur = t.ok_or(GeoElanError::MissingDuration)?;
                    Ok((dop, dur.as_seconds_f64()))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::Distance => source.geo(None, None)?
                .dilution_of_precision_d()
                .map(|(d, dst)| {
                    let dop = d.ok_or(GeoElanError::DataTypeUnavailable(DataType::DilutionOfPrecision))?;
                    Ok((dop, dst))
                })
                .collect::<Result<(Vec<f64>, Vec<f64>), GeoElanError>>()?,
            DataType::None => return Err(GeoElanError::PlotDataTypeNotSpecified),
            _ => return Err(GeoElanError::PlotInvalidXAxisType(x_axis_type.as_str().to_owned()))
        };

        let mut plot = Self {
            x_axis_type: *x_axis_type,
            y_axis_type: DataType::DilutionOfPrecision,
            x_axis: value,
            y_axis_x: y_x,
            y_axis_y: Vec::new(),
            y_axis_z: Vec::new(),
            ..Self::default()
        };

        if add_plot_points {
            plot.gui_plot_points_mut();
        }

        Ok(plot)
    }

    pub fn to_csv(&self) -> String {
        // if the y-vales (of x, y, z) values on y-axis are empty
        // so are z-values
        let mut csv: Vec<String> = Vec::new();
        match self.y_axis_y.is_empty() {
            true => {
                csv.push(format!("{},{}",
                    self.x_axis_type.as_str(),
                    self.y_axis_type.as_str()
                ));
                self.x_axis
                    .iter()
                    .zip(self.y_axis_x.iter())
                    .for_each(|(x, y_x)| csv.push(format!("{x},{y_x}")));
            },
            false => {
                csv.push(format!("{},{}-X,{}-Y,{}-Z",
                    self.x_axis_type.as_str(),
                    self.y_axis_type.as_str(),
                    self.y_axis_type.as_str(),
                    self.y_axis_type.as_str(),
                ));
                self.x_axis
                    .iter()
                    .zip(self.y_axis_x.iter())
                    .zip(self.y_axis_y.iter())
                    .zip(self.y_axis_z.iter())
                    .for_each(|(((x, y_x), y_y), y_z)| csv.push(format!("{x},{y_x},{y_y},{y_z}")));
            }
        }

        csv.join("\n")
    }

    pub fn write_csv(&self, path: &Path) -> Result<PathBuf, GeoElanError> {
        let suffix = format!("-{}-{}",
            self.y_axis_type.as_str().to_lowercase(),
            self.x_axis_type.as_str().to_lowercase()
        );

        let csv_outpath = affix_file_name(path, None, Some(&suffix), None, None);

        let mut file = File::create_new(&csv_outpath)?;
        let csv_str = self.to_csv();
        file.write_all(&csv_str.as_bytes())?;

        Ok(csv_outpath)
    }
}
