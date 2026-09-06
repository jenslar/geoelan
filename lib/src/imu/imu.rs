use std::{fs::File, io::Write, path::{Path, PathBuf}};

use gpmf_rs::Gpmf;
use insta_rs::InstaSession;
use log::info;
use time::{Duration, OffsetDateTime, PrimitiveDateTime};

use crate::{
    GeoElanError,
    Source,
    SourceSession,
    affix_file_name,
    imu::{ImuSample, ImuType},
};

pub struct Imu {
    start_time: PrimitiveDateTime,
    r#type: ImuType,
    samples: Vec<ImuSample>,
}

impl Default for Imu {
    fn default() -> Self {
        Self {
            start_time: {
                let dt = OffsetDateTime::now_utc();
                PrimitiveDateTime::new(dt.date(), dt.time())
            },
            r#type: Default::default(),
            samples: Default::default()
        }
    }
}

impl Imu {
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn imutype(&self) -> ImuType {
        self.r#type
    }

    /// Returns an iterator over samples.
    pub fn samples(&self) -> impl Iterator<Item = &ImuSample> {
        self.samples.iter()
    }

    /// Returns an iterator over x values.
    pub fn x(&self) -> impl Iterator<Item = f64> {
        self.samples().map(|sample| sample.x)
    }

    /// Returns an iterator over x values with timestamps.
    pub fn x_t(&self) -> impl Iterator<Item = (f64, Duration)> {
        self.samples().map(|sample| (sample.x, sample.time))
    }

    /// Returns an iterator over x values with increasing timestamps.
    pub fn x_t_inc(&self) -> impl Iterator<Item = (f64, Duration)> {
        let mut time = Duration::ZERO;
        self
            .samples()
            .map(move |sample| {
                let t = time.to_owned();
                time += sample.time;
                (sample.x, t)
            })
    }

    pub fn x_min(&self) -> Option<f64> {
        self.x().min_by(|f1, f2| f1.total_cmp(f2))
    }

    pub fn x_max(&self) -> Option<f64> {
        self.x().max_by(|f1, f2| f1.total_cmp(f2))
    }

    /// Returns an iterator over y values.
    pub fn y(&self) -> impl Iterator<Item = f64> {
        self.samples().map(|sample| sample.y)
    }

    /// Returns an iterator over y values with timestamps.
    pub fn y_t(&self) -> impl Iterator<Item = (f64, Duration)> {
        self.samples().map(|sample| (sample.y, sample.time))
    }

    /// Returns an iterator over y values with increasing timestamps.
    pub fn y_t_inc(&self) -> impl Iterator<Item = (f64, Duration)> {
        let mut time = Duration::ZERO;
        self
            .samples()
            .map(move |sample| {
                let t = time.to_owned();
                time += sample.time;
                (sample.y, t)
            })
    }

    pub fn y_min(&self) -> Option<f64> {
        self.y().min_by(|f1, f2| f1.total_cmp(f2))
    }

    pub fn y_max(&self) -> Option<f64> {
        self.y().max_by(|f1, f2| f1.total_cmp(f2))
    }

    /// Returns an iterator over z values.
    pub fn z(&self) -> impl Iterator<Item = f64> {
        self.samples().map(|sample| sample.z)
    }

    /// Returns an iterator over z values with timestamps.
    pub fn z_t(&self) -> impl Iterator<Item = (f64, Duration)> {
        self.samples().map(|sample| (sample.z, sample.time))
    }

    /// Returns an iterator over z values with increasing timestamps.
    pub fn z_t_inc(&self) -> impl Iterator<Item = (f64, Duration)> {
        let mut time = Duration::ZERO;
        self
            .samples()
            .map(move |sample| {
                let t = time.to_owned();
                time += sample.time;
                (sample.z, t)
            })
    }

    pub fn z_min(&self) -> Option<f64> {
        self.z().min_by(|f1, f2| f1.total_cmp(f2))
    }

    pub fn z_max(&self) -> Option<f64> {
        self.z().max_by(|f1, f2| f1.total_cmp(f2))
    }

    /// Returns an iterator over sample values as `(x, y, z)`.
    pub fn xyz(&self) -> impl Iterator<Item = (f64, f64, f64)> {
        self.samples().map(|sample| (sample.x, sample.y, sample.z))
    }

    /// Returns an iterator over sample values and timestamp as `(x, y, z, time)`.
    pub fn xyz_t(&self) -> impl Iterator<Item = (f64, f64, f64, Duration)> {
        self.samples().map(|sample| (sample.x, sample.y, sample.z, sample.time))
    }

    /// Returns an iterator over sample values and increasing timestamp as `(x, y, z, time)`.
    pub fn xyz_t_inc(&self) -> impl Iterator<Item = (f64, f64, f64, Duration)> {
        let mut time = Duration::ZERO;
        self
            .samples()
            .map(move |sample| {
                let t = time.to_owned();
                time += sample.time;
                (sample.x, sample.y, sample.z, t)
            })
    }

    pub fn xyz_min(&self) -> Option<(f64, f64, f64)> {
        let x_min = self.x_min()?;
        let y_min = self.y_min()?;
        let z_min = self.z_min()?;
        Some((x_min, y_min, z_min))
    }

    pub fn xyz_max(&self) -> Option<(f64, f64, f64)> {
        let x_max = self.x_max()?;
        let y_max = self.y_max()?;
        let z_max = self.z_max()?;
        Some((x_max, y_max, z_max))
    }

    /// Returns an iterator over the magnitudes/vector length of the sample values.
    pub fn magnitude(&self) -> impl Iterator<Item = f64> {
        self.samples().map(|sample| sample.magnitude())
    }

    /// Returns an iterator over the magnitudes/vector length and timestamps for the
    /// sample values as `(magnitude, time)`.
    pub fn magnitude_t(&self) -> impl Iterator<Item = (f64, Duration)> {
        self.samples().map(|sample| sample.magnitude_t())
    }

    /// Returns an iterator over the magnitudes/vector length and increasing timestamps for the
    /// sample values as `(magnitude, time)`.
    pub fn magnitude_t_inc(&self) -> impl Iterator<Item = (f64, Duration)> {
        let mut time = Duration::ZERO;
        self
            .samples()
            .map(move |sample| {
                let (mag, t_delta) = sample.magnitude_t();
                let t = time.to_owned();
                time += t_delta;
                (mag, t)
            })
    }

    pub fn downsample(self, downsample_factor: usize) -> Imu {
        Self {
            samples: downsample_samples(&self.samples, downsample_factor),
            ..self
        }
    }

    pub fn downsample_mut(&mut self, downsample_factor: usize) {
        self.samples = downsample_samples(&self.samples, downsample_factor);
    }

    pub fn from_source(source: &mut Source, imu_type: ImuType) -> Result<Imu, GeoElanError> {
        match source.session_mut() {
            SourceSession::GoPro(go_pro_session) => {
                let gpmf = go_pro_session.gpmf()?;
                Self::from_gopro(&gpmf, imu_type)
            },
            SourceSession::Insta360(insv_session) => Self::from_insta(insv_session, imu_type),
            SourceSession::None => Err(GeoElanError::NoInput),
        }
    }

    fn from_gopro(gpmf: &Gpmf, imu_type: ImuType) -> Result<Imu, GeoElanError> {
        let imu_gpmf = gpmf_rs::Imu::new(gpmf, &imu_type.into())
            .ok_or(GeoElanError::NoImuData(imu_type.to_owned()))?;

        // average sample duration as fractional seconds
        let avg_sample_duration = imu_gpmf.sample_duration()
            .ok_or(GeoElanError::NoImuDuration(imu_type.to_owned()))?;

        let samples = imu_gpmf.samples.iter()
            .enumerate()
            .map(|(i, s)| ImuSample {
                // use iteration index and average duraation to set timestamp
                time: Duration::seconds_f64(i as f64 * avg_sample_duration),
                x: s.x,
                y: s.y,
                z: s.z,
            })
            .collect::<Vec<_>>();

        Ok(Self {
            start_time: gpmf.creation_time.ok_or(GeoElanError::MissingCreationTime)? + imu_gpmf.timestamp.unwrap_or_default(),
            r#type: imu_type.to_owned(),
            samples,
        })
    }

    /// Returns IMU data from insta360 camera.
    fn from_insta(insta: &mut InstaSession, imu_type: ImuType) -> Result<Imu, GeoElanError> {
        let imu_insta = insta.imu()?;

        // Determine start time for sensor data.
        let insta_creation_time = insta.creation_time()
            .ok_or(GeoElanError::MissingCreationTime)?;

        let samples: Vec<ImuSample> = match imu_type {
            ImuType::Accelerometer
            | ImuType::AccelerometerMagnitude => {
                imu_insta
                    .accelerometer_t()
                    .map(|(x, y, z, time)| {
                        ImuSample { time, x, y, z }

                    })
                    .collect()
            },
            ImuType::Gyroscope
            | ImuType::GyroscopeMagnitude => {
                imu_insta
                    .gyroscope_t()
                    .map(|(x, y, z, time)| {
                        ImuSample { time, x, y, z }
                    })
                    .collect()
            },
            // Only accelerometer and gyroscope on insta cameras so far.
            _ => return Err(GeoElanError::NoImuData(imu_type.to_owned())),
        };

        Ok(Self {
            start_time: insta_creation_time,
            r#type: imu_type.to_owned(),
            samples,
        })
    }

    /// Generates a string with tab-separated
    /// rows with the shape `X, Y, Z, MILLISECONDS`.
    pub fn to_tsv(
        &self,
    ) -> String {
        // Generate TSV-string with four columns: x, y, z, time in milliseconds (float)
        self.xyz_t()
            .map(|(x, y, z, t)| format!("{x}\t{y}\t{z}\t{}\n", t.whole_milliseconds()))
            .collect()
    }

    /// Writes a file with tab-separated
    /// rows with the shape `X, Y, Z, MILLISECONDS`.
    ///
    /// Adds suffix to file name according to IMU type:
    /// - accelerometer -> "-acc"
    /// - gyroscope -> "-gyr"
    pub fn write_tsv(
        &self,
        path: &Path,
    ) -> Result<PathBuf, GeoElanError> {
        let imu_str = self.to_tsv();

        let suffix = match self.imutype() {
            ImuType::Accelerometer => "-acc",
            ImuType::Gyroscope => "-gyr",
            _ => "-unknown",
        };

        let tsv_outpath = affix_file_name(path, None, Some(suffix), None, None);

        let mut file = File::create_new(&tsv_outpath)?;
        file.write_all(&imu_str.as_bytes())?;

        Ok(tsv_outpath)
    }
}

/// Downsample IMU sample, returning at least one sample if `downsample_factor`
/// exceeds the number of samples.
/// If `downsample_factor` is 0 or 1 samples are returned untouched.
fn downsample_samples(samples: &[ImuSample], mut downsample_factor: usize) -> Vec<ImuSample> {
    match downsample_factor {
        0 | 1 => return samples.to_vec(),
        f if f > samples.len() => downsample_factor = samples.len(),
        _ => ()
    }
    let chunks = samples.chunks_exact(downsample_factor);
    let remaining = chunks.remainder();
    let rem_len = remaining.len();
    let mut samples = chunks
        .map(|slice| {
            let (x_sum, y_sum, z_sum, t) = slice.iter()
                .fold((0.,0.,0.,0.), |acc, xyz_t| (
                    acc.0 + xyz_t.x,
                    acc.1 + xyz_t.y,
                    acc.2 + xyz_t.z,
                    acc.3 + xyz_t.time().as_seconds_f64()
                ));
            ImuSample {
                time: Duration::seconds_f64(t / slice.len() as f64),
                x: x_sum / slice.len() as f64,
                y: y_sum / slice.len() as f64,
                z: z_sum / slice.len() as f64,
            }
        })
        .collect::<Vec<_>>();

    // Add remaining samples if any (sample factor = rem_len)
    // Need ensure any samples are left to avoid division by 0 -> NaN
    if rem_len > 0 {
        let (x_sum, y_sum, z_sum, t) = remaining.iter()
            .fold((0.,0.,0.,0.), |acc, xyz_t| (
                acc.0 + xyz_t.x,
                acc.1 + xyz_t.y,
                acc.2 + xyz_t.z,
                acc.3 + xyz_t.time().as_seconds_f64()
            ));
        samples.push(ImuSample {
            time: Duration::seconds_f64(t / rem_len as f64),
            x: x_sum / rem_len as f64,
            y: y_sum / rem_len as f64,
            z: z_sum / rem_len as f64,
        });
    }

    samples
}
