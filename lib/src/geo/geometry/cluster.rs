use std::collections::HashSet;
use std::f64;
use std::str::FromStr;

use eaf_rs::Tier;
use gpmf_rs::{GoProSession, Gpmf};
use insta_rs::{InstaSession, InstaError, RecordType};
use rayon::iter::{IntoParallelRefIterator, IntoParallelRefMutIterator, ParallelIterator};
use time::{Duration, OffsetDateTime};
use time::ext::NumericalDuration;
use wkt::Wkt;

use crate::eaf::eaf_annotation_values_from_cluster;
use crate::geo::{
    GeoAttribute,
    GeoAttributes,
    GeoMultiCluster,
    GeoPoint,
    GeoShape,
    GeoType,
    PointReductionType,
    SatelliteLockLevel,
    average_points,
    downsample_points,
    haversine,
    midpoint,
};
use crate::{GeoElanError, Source, SourceSession};

/// A point cluster.
#[derive(Debug, Default, Clone)]
pub struct GeoCluster {
    pub(crate) points: Vec<GeoPoint>,
    /// Attributes for the entire cluster.
    pub(crate) attributes: GeoAttributes,
}

impl GeoCluster {
    pub fn from_points(
        points: &[GeoPoint],
    ) -> Self {
        Self {
            points: points.to_owned(),
            attributes: GeoAttributes::average_from_points(points)
        }
    }

    pub fn from_tier(
        eaf_geo_tier: &Tier,
    ) -> Self {
        let points: Vec<_> = eaf_geo_tier
            .iter()
            .map(GeoPoint::from)
            .collect();
        Self::from_points(&points)
    }

    pub fn from_source(
        source: &mut Source,
        min_satellite_lock_level: Option<u32>, // gopro only
        max_dilution_of_precision: Option<f64>, // gopro only
        description: Option<&str>,
    ) -> Result<Self, GeoElanError> {
        // currently need mut for insta sessions
        match source.session_mut() {
            SourceSession::GoPro(go_pro_session) => {
                Self::from_gopro_session(
                    go_pro_session,
                    max_dilution_of_precision,
                    min_satellite_lock_level,
                    description
                )
            },
            SourceSession::Insta360(insv_session) => {
                Self::from_insta_session(insv_session, description)
            },
            SourceSession::None => Err(GeoElanError::NoInput),
        }
    }

    pub fn from_gopro_gpmf(
        gpmf: &Gpmf,
        max_dilution_of_precision: Option<f64>,
        min_satellite_lock: Option<u32>,
        description: Option<&str>,
    ) -> Result<Self, GeoElanError> {
        let mut cluster = Self::default();

        cluster.points = gpmf.gps()
            .prune(min_satellite_lock, max_dilution_of_precision)
            .into_iter()
            .map(GeoPoint::from)
            .collect();
        cluster.attributes = GeoAttributes::average_from_points(&cluster.points);
        // Relace point durations with MP4 duration.
        // (is this not derived already?)
        let duration = gpmf.duration
            .ok_or(GeoElanError::MissingDuration)?;
        cluster.set_timedelta(&duration);
        cluster.attributes.add_attribute(
            &GeoAttribute::Duration(duration)
        );
        if let Some(descr) = description {
            cluster.add_global_attribute(
                &GeoAttribute::Description(descr.to_owned())
            );
        };

        Ok(cluster)
    }

    pub fn from_gopro_session(
        session: &GoProSession,
        max_dilution_of_precision: Option<f64>,
        min_satellite_lock: Option<u32>,
        description: Option<&str>,
    ) -> Result<Self, GeoElanError> {
        let mut cluster = Self::default();

        cluster.points = session.gps()?
            .prune(min_satellite_lock, max_dilution_of_precision)
            .into_iter()
            // .inspect(|p| println!("GOPRO {p:#?}"))
            .map(GeoPoint::from) // VERIFIED: satellite lock properly set here
            // .inspect(|p| println!("GEOP {p:#?}"))
            .collect();
        cluster.attributes = GeoAttributes::average_from_points(&cluster.points);
        // Relace point durations with session duration.
        // (is this not derived already?)
        let duration = session.duration();
        cluster.set_timedelta(&duration);
        cluster.attributes.add_attribute(
            &GeoAttribute::Duration(duration)
        );
        if let Some(descr) = description {
            cluster.add_global_attribute(
                &GeoAttribute::Description(descr.to_owned())
            );
        };

        Ok(cluster)
    }

    pub fn from_insta_session(
        session: &mut InstaSession,
        description: Option<&str>,
        // offset_hours: Option<i64>,
    ) -> Result<Self, GeoElanError> {
        let mut cluster = Self::default();

        // Return default if noting logged (no GPS remote)
        let session_cluster = match session.geo() {
            Ok(c) => c,
            // Don't return error if read is ok but there is nothing logged.
            Err(InstaError::MissingOffset(RecordType::Gps)) => return Ok(Self::default()),
            Err(err) => return Err(err.into())
        };

        cluster.points = session_cluster
            .into_iter()
            .map(GeoPoint::from)
            .collect();
        let duration = session.duration();
        cluster.set_timedelta(&duration);
        cluster.add_global_attribute(
            &GeoAttribute::Duration(duration)
        );
        if let Some(descr) = description {
            cluster.add_global_attribute(
                &GeoAttribute::Description(descr.to_owned())
            );
        };

        Ok(cluster)
    }

    /// Flattens "linear" geometry shapes to geo cluster.
    /// Circle shapes returns its center points as they are conceptually closer to a single point,
    /// and the polygon does not represent a temporal point sequence.
    pub fn from_geoshape(shape: &GeoShape) -> Self {
        match shape {
            GeoShape::Point { cluster, .. } => cluster.to_owned(),
            // Important: returns center points,
            // NOT generated polygon around those points
            GeoShape::Circle { center_points, .. } => center_points.to_owned(),
            GeoShape::LineString { cluster, .. } => cluster.to_owned(),
            GeoShape::MultiLineString { multicluster, .. } => Self {
                points: multicluster.iter_points().cloned().collect(),
                attributes: multicluster.global_attributes().to_owned(),
            },
        }
    }

    /// Converts current geometry shape to ELAN annotation values
    /// (`Vec<(String, i64, i64)>`).
    pub fn to_eaf_annotation_values(&self) -> Result<Vec<(String, i64, i64)>, GeoElanError> {
        eaf_annotation_values_from_cluster(self)
    }

    /// Generates an ELAN tier from underlying point values.
    /// Returns error if no annotations can be generated (e.g. no points).
    pub fn to_eaf_tier(&self, tier_id: &str) -> Result<Tier, GeoElanError> {
        let annotation_values = self.to_eaf_annotation_values()?;
        Ok(Tier::main_from_values(&annotation_values, tier_id, None)?)
    }

    /// Apply annotation values from tier.
    /// Any point that intersects with an annotation
    /// timespan inherits its value as description.
    ///
    /// > Note: Possible design issue in locations where GPS has little or no line of sight.
    /// >
    /// > Currently checks whether the annoation timespan
    /// > intersects with the points "lifetime" as in
    /// > duration until the next point is logged.
    /// > The risk is that if the GPS does not log
    /// > anything for a very long time, the last position
    /// > will have a very long "lifetime" and mapped
    /// > to events that in reality occurred some distance
    /// > away from the last "good" point.
    pub(crate) fn add_descriptions_from_tier(
        &mut self,
        eaf_feature_tier: &Tier,
    ) {
        // Assuming number of points >> number of annotations
        self.par_iter_points_mut()
            .for_each(|point| {
                eaf_feature_tier.annotations
                    .iter()
                    .find(|annotation| {
                        if let (Some(start), Some(end)) = annotation.timeslot_value() {
                            point.timespan_intersects(
                                start.milliseconds(),
                                end.milliseconds()
                            )
                        } else {
                            false
                        }
                    })
                    .map(|annotation| point.add_desciption(annotation.value().as_str()));
            });
    }

    pub(crate) fn with_descriptions_from_tier(
        self,
        eaf_feature_tier: &Tier,
    ) -> GeoCluster {
        let mut clusters = self;
        clusters.add_descriptions_from_tier(eaf_feature_tier);
        clusters
    }

    pub fn with_global_attribute(self, attribute: &GeoAttribute) -> Self {
        Self {
            attributes: self.attributes.with_attribute(attribute),
            ..self
        }
    }

    pub fn with_description(self, description: &str) -> Self {
        Self {
            attributes: self.attributes
                .with_attribute(&GeoAttribute::Description(description.to_owned())),
            ..self
        }
    }

    pub fn global_attributes(&self) -> &GeoAttributes {
        &self.attributes
    }

    pub fn add_global_attribute(&mut self, attribute: &GeoAttribute) {
        self.attributes.add_attribute(attribute);
    }

    /// Add a single point.
    pub fn add_point(&mut self, point: &GeoPoint) {
        self.points.push(point.to_owned());
        self.attributes = GeoAttributes::average_from_points(&self.points);
    }

    /// Add multiple points.
    pub fn add_points(&mut self, points: &[GeoPoint]) {
        self.points.extend_from_slice(points);
        self.attributes = GeoAttributes::average_from_points(&self.points);
    }

    /// Returns an iterator over all points.
    pub fn iter_points(&self) -> impl Iterator<Item = &GeoPoint> {
        self.points.iter()
    }

    /// Returns an mutable iterator over all points.
    pub fn iter_points_mut(&mut self) -> impl Iterator<Item = &mut GeoPoint> {
        self.points.iter_mut()
    }

    /// Returns a parallel iterator over all points.
    pub fn par_iter_points(&self) -> impl ParallelIterator<Item = &GeoPoint> {
        self.points.par_iter()
    }

    /// Returns a mutable, parallel iterator over all points.
    pub fn par_iter_points_mut(&mut self) -> impl ParallelIterator<Item = &mut GeoPoint> {
        self.points.par_iter_mut()
    }

    pub fn points(&self) -> &[GeoPoint] {
        self.points.as_slice()
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn first(&self) -> Option<&GeoPoint> {
        self.points.first()
    }

    pub fn last(&self) -> Option<&GeoPoint> {
        self.points.last()
    }

    pub fn center(&self) -> GeoPoint {
        average_points(self.points())
    }

    // pub fn sort_chronologically(&mut self) {
    //     self.points
    //         .sort_by_key(|p| p.point().timestamp().to_owned());
    // }

    // /// Returns latitude dependent average point for the cluster
    // /// (weighted "center").
    // ///
    // /// > Note: Prune on dilution of precision and satellite lock level (GoPro),
    // /// > *before* averaging.
    // pub fn average(&self) -> GeoPoint {
    //     average_points(&self.points)
    // }

    /// Returns an iterator over latitudes.
    pub fn latitude(&self) -> impl Iterator<Item = f64> {
        self
            .iter_points()
            .map(|p| p.latitude())
    }

    /// Returns an iterator over latitudes with increasing timestamps.
    pub fn latitude_t(&self) -> impl Iterator<Item = (f64, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.latitude(), point.timestamp()))
    }

    /// Returns an iterator over latitudes with increasing distance.
    pub fn latitude_d(&self) -> impl Iterator<Item = (f64, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.latitude(), point.longitude())
                };
                last_lat_lon = Some((point.latitude(), point.longitude()));
                (point.latitude(), distance_km)
            })
    }

    /// Returns an iterator over longitudes.
    pub fn longitude(&self) -> impl Iterator<Item = f64> {
        self
            .iter_points()
            .map(|p| p.longitude())
    }

    /// Returns an longitudes over altitudes with increasing timestamps.
    pub fn longitude_t(&self) -> impl Iterator<Item = (f64, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.longitude(), point.timestamp()))
    }

    /// Returns an longitudes over altitudes with increasing timestamps.
    pub fn longitude_t_or_default(&self) -> impl Iterator<Item = (f64, Duration)> {
        self
            .iter_points()
            .map(|point| (point.longitude(), point.timestamp().unwrap_or_default()))
    }

    /// Returns an iterator over longitudes with increasing distance.
    pub fn longitude_d(&self) -> impl Iterator<Item = (f64, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.longitude(), distance_km)
            })
    }

    /// Returns an iterator over altitudes.
    pub fn altitude(&self) -> impl Iterator<Item = Option<f64>> {
        self
            .iter_points()
            .map(|point| point.altitude())
    }

    /// Returns an iterator over altitudes with increasing timestamps.
    pub fn altitude_t(&self) -> impl Iterator<Item = (Option<f64>, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.altitude(), point.timestamp()))
    }

    /// Returns an iterator over altitudes with increasing timestamps.
    pub fn altitude_t_or_default(&self) -> impl Iterator<Item = (f64, Duration)> {
        self
            .iter_points()
            .map(|point| (
                point.altitude().unwrap_or_default(),
                point.timestamp().unwrap_or_default()))
    }

    /// Returns an iterator over altitudes with increasing distance.
    pub fn altitude_d(&self) -> impl Iterator<Item = (Option<f64>, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.altitude(), distance_km)
            })
    }

    /// Description set at point cluster level.
    pub fn global_description(&self) -> Option<&str> {
        self.attributes.description()
    }

    /// Timestamp of first point relative to video start.
    pub fn timestamp_start(&self) -> Option<Duration> {
        self
            .first()
            .and_then(|p| p.timestamp())
    }

    /// Timestamp of last point relative to video start.
    ///
    /// Setting `lifetime` to `true` returns an
    /// end timestamp that extends beyond the timestamp
    /// for the last point to reflect the cluster's
    /// lifetime/timespan - its "validity". I.e. the duration
    /// until the next point, outside this cluster, was logged.
    pub fn timestamp_end(
        &self,
        lifetime: bool
    ) -> Option<Duration> {
        match lifetime {
            true => Some(self.duration()),
            false => self
                .last()
                .and_then(|p| p.timestamp())
        }
    }

    /// Start datetime.
    pub fn datetime_start(&self) -> Option<OffsetDateTime> {
        self
            .first()
            .and_then(|p| p.datetime())
    }

    /// End datetime.
    ///
    /// Setting `lifetime` to `true` returns an
    /// end datetime that extends beyond the timestamp
    /// for the last point to reflect the cluster's
    /// lifetime/timespan - its "validity". I.e. the duration
    /// until the next point, outside this cluster, was logged.
    pub fn datetime_end(
        &self,
        lifetime: bool
    ) -> Option<OffsetDateTime> {
        match lifetime {
            true => Some(self.datetime_start()? + self.duration()),
            false => self
                .last()
                .and_then(|p| p.datetime())
        }
    }

    /// Returns an iteratover over individual point descriptions.
    pub fn description(&self) -> impl Iterator<Item = Option<&str>> {
        self.
            iter_points()
            .map(|p| p.description())
    }

    pub fn speed2d(&self) -> impl Iterator<Item = Option<f64>> {
        self.
            iter_points()
            .map(|p| p.speed2d())
    }

    pub fn speed2d_or_default(&self) -> impl Iterator<Item = f64> {
        self.
            iter_points()
            .map(|p| p.speed2d().unwrap_or_default())
    }

    /// Returns an iterator over 2D speed (scalar) with increasing timestamps.
    pub fn speed2d_t(&self) -> impl Iterator<Item = (Option<f64>, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.speed2d(), point.timestamp()))
    }

    /// Returns an iterator over 2D speed (scalar) with increasing distance.
    pub fn speed2d_d(&self) -> impl Iterator<Item = (Option<f64>, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.speed2d(), distance_km)
            })
    }

    pub fn speed3d(&self) -> impl Iterator<Item = Option<f64>> {
        self
            .iter_points()
            .map(|p| p.speed3d())
    }

    /// Returns an iterator over 3D speed (scalar) with increasing timestamps.
    /// Note that 3D speed is not present for all devices. 2D and 3D speed
    /// may be logged as a single "speed" value for some devices.
    /// Only the discontinued Garmin VIRB logged velocity as
    /// a 3-axis vector value.
    pub fn speed3d_t(&self) -> impl Iterator<Item = (Option<f64>, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.speed3d(), point.timestamp()))
    }

    /// Returns an iterator over 3D speed (scalar) with increasing distance.
    /// Note that 3D speed is not present for all devices. 2D and 3D speed
    /// may be logged as a single "speed" value for some devices.
    /// Only the discontinued Garmin VIRB logged velocity as
    /// a 3-axis vector value.
    pub fn speed3d_d(&self) -> impl Iterator<Item = (Option<f64>, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.speed3d(), distance_km)
            })
    }

    /// GoPro only. Returns min satellite lock level in the cluster
    /// if set.
    pub fn satellite_lock_level_min(&self) -> Option<SatelliteLockLevel> {
        self.iter_points()
            .filter_map(|p| p.satellite_lock_level())
            .min()
    }

    /// GoPro only. Returns max satellite lock level in the cluster
    /// if set.
    pub fn satellite_lock_level_max(&self) -> Option<SatelliteLockLevel> {
        self.iter_points()
            .filter_map(|p| p.satellite_lock_level())
            .max()
    }

    /// GoPro only. Returns an iterator over satellite lock level.
    pub fn satellite_lock_level(&self) -> impl Iterator<Item = Option<SatelliteLockLevel>> {
        self
            .iter_points()
            .map(|point| point.satellite_lock_level())
    }

    /// GoPro only. Returns an iterator over satellite lock level with increasing timestamps.
    pub fn satellite_lock_level_t(&self) -> impl Iterator<Item = (Option<SatelliteLockLevel>, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.satellite_lock_level(), point.timestamp()))
    }

    /// Returns an iterator over satellite lock level with increasing distance.
    pub fn satellite_lock_level_d(&self) -> impl Iterator<Item = (Option<SatelliteLockLevel>, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.satellite_lock_level(), distance_km)
            })
    }

    /// GoPro only. Returns an iterator over dilution of precision.
    pub fn dilution_of_precision(&self) -> impl Iterator<Item = Option<f64>> {
        self
            .iter_points()
            .map(|point| point.dilution_of_precision())
    }

    /// GoPro only. Returns an min dilution of precision for the cluster.
    pub fn dilution_of_precision_min(&self) -> Option<f64> {
        self
            .iter_points()
            .filter_map(|p| p.dilution_of_precision())
            .min_by(|dop_a, dop_b| dop_a.total_cmp(dop_b))
    }

    /// GoPro only. Returns an max dilution of precision for the cluster.
    pub fn dilution_of_precision_max(&self) -> Option<f64> {
        self
            .iter_points()
            .filter_map(|p| p.dilution_of_precision())
            .max_by(|dop_a, dop_b| dop_a.total_cmp(dop_b))
    }

    /// GoPro only. Returns an iterator over dilution of precision with increasing timestamps.
    pub fn dilution_of_precision_t(&self) -> impl Iterator<Item = (Option<f64>, Option<Duration>)> {
        self
            .iter_points()
            .map(|point| (point.dilution_of_precision(), point.timestamp()))
    }

    /// Returns an iterator over dilution of precision with increasing distance.
    pub fn dilution_of_precision_d(&self) -> impl Iterator<Item = (Option<f64>, f64)> {
        let mut distance_km = 0.;
        let mut last_lat_lon: Option<(f64, f64)> = None;
        self
            .iter_points()
            .map(move |point| {
                if let Some((lat, lon)) = last_lat_lon {
                    distance_km += haversine(lat, lon, point.longitude(), point.longitude())
                };
                last_lat_lon = Some((point.longitude(), point.longitude()));
                (point.dilution_of_precision(), distance_km)
            })
    }

    /// Averages the cluster to a single point.
    pub fn average(&self) -> GeoPoint {
        let mut point = average_points(self.points());
        if let Some(description) = self.global_description() {
            point.add_desciption(description);
        };
        point
    }

    /// Returns 3D distance covered in kilometers along the great arc,
    /// following the track points.
    ///
    /// For GoPro it is best to first prune
    /// on satellite lock level and
    /// dilution of precision, otherwise
    /// bad points will be included when
    /// calculating distane.
    pub fn distance(&self) -> f64 {
        self.points.windows(2)
            .fold(0., |acc: f64, points| acc + points[0].distance_2d(&points[1]))
    }

    /// Returns distance between the first and last point in sequence.
    pub fn displacement(&self) -> f64 {
        if let (Some(first), Some(last)) = (self.first(), self.last()) {
            return first.distance_2d(last)
        }
        0.0
    }

    /// Returns summed duration.
    /// First checks duration global attribute,
    /// then sums point durations.
    /// Returns zero if neither are set.
    ///
    /// This duration extends beyond the timestamp
    /// for the last point to reflect the cluster's
    /// lifetime, its "validity". I.e. the duration
    /// until the next point, outside this cluster, was logged.
    pub fn duration(&self) -> Duration {
        match self.attributes.duration() {
            Some(duration) => duration,
            None => self.iter_points()
                .filter_map(|p| p.duration())
                .sum()
        }
    }

    pub fn shape_polygon(
        &self,
        radius: f64,
        vertices: u8,
    ) -> Result<GeoShape, GeoElanError> {
        let mut cluster = self.to_owned();
        cluster.close()?;
        let geotype = GeoType::Circle {
            radius,
            vertices,
            reduction: PointReductionType::MidPoint,
        };
        Ok(GeoShape::Circle {
            geotype,
            center_points: cluster.to_owned(),
            multicluster: GeoMultiCluster {
                clusters: cluster
                    .iter_points()
                    .map(|p| p.circle(radius, vertices))
                    .collect(),
                attributes: cluster.global_attributes().to_owned(),
            },
        })
    }

    pub fn shape_linestring(&self) -> GeoShape {
        GeoShape::LineString {
            geotype: GeoType::LineString,
            cluster: self.to_owned(),
        }
    }

    pub fn wkt_polygon_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let mut cluster = self.to_owned();
        cluster.close()?;

        let wkt = Wkt::from_str(&format!("POLYGON ZM ({})",
            self.wkt_inner()
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    pub fn wkt_multipoint_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let wkt = Wkt::from_str(&format!("MULTIPOINT ZM ({})",
            self.wkt_inner()
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    pub fn wkt_linestring_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let wkt = Wkt::from_str(&format!("LINESTRING ZM ({})",
            self.wkt_inner()
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    /// Returns the "inner" (data) part of
    /// a WKT ZM representation as `"LON1 LAT1 ALT1 TIME1, LON2 LAT2 ALT2 TIME2, ..."`.
    /// For e.g. generating linestrings, and polygons.
    pub fn wkt_inner(&self) -> String {
        self.iter_points()
            .map(|p| p.wkt_inner(None))
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn prune(
        self,
        min_satellite_lock: Option<u32>,
        max_dilution_of_precision: Option<f64>
    ) -> Self {
        // GoPro has three levels: 0, 2, 3 (No lock, 2D lock, 3D lock)
        let min_lock = min_satellite_lock
            .unwrap_or(0); // set to 0 to let all pass through
        let max_dop = max_dilution_of_precision
            .unwrap_or(f64::MAX); // set to MAX/+INF to let all pass through
        Self {
            points: self.points
                .into_iter()
                .filter(|p| {
                    let lock = p.satellite_lock_level().map(|l| l as u32).unwrap_or(0);
                    let dop = p.dilution_of_precision().unwrap_or(f64::MAX);

                    dop <= max_dop && lock >= min_lock
                })
                .collect::<Vec<_>>(),
            ..self
        }
    }

    pub fn prune_mut(
        &mut self,
        min_satellite_lock: Option<u32>,
        max_dilution_of_precision: Option<f64>
    ) -> usize {
        // GoPro has four levels: 0, 2, 3 (No lock, 2D lock, 3D lock)
        let min_lock = min_satellite_lock.unwrap_or(u32::MIN); // set to 0 to let all pass through
        let max_dop = max_dilution_of_precision.unwrap_or(f64::MAX); // set to MAX/+INF to let all pass through

        let mut pruned: usize = 0;

        self.points
            .retain_mut(|p| {
                let lock = p.satellite_lock_level().map(|s| s as u32).unwrap_or(u32::MIN);
                let dop = p.dilution_of_precision().unwrap_or(f64::MAX);
                let retain = dop <= max_dop && lock >= min_lock;
                if !retain {
                    pruned += 1;
                }
                retain
            });
        pruned
    }

    pub fn from_eaf_tier(
        eaf_geo_tier: &Tier,
        description: Option<&str>,
    ) -> Self {
        let mut cluster = Self::default();

        cluster.points = eaf_geo_tier.annotations
            .iter()
            .map(GeoPoint::from)
            .collect::<Vec<_>>();
        // Duration not crucial here,
        // since it is used as timespans for ELAN
        // annotations, not when
        let duration: Duration = cluster.iter_points()
            .filter_map(|p| p.duration())
            .sum();
        cluster.add_global_attribute(
            &GeoAttribute::Duration(duration)
        );
        if let Some(descr) = description {
            cluster.add_global_attribute(
                &GeoAttribute::Description(descr.to_owned())
            );
        };

        cluster
    }

    /// Sets time between points to use as ELAN annotation timespan
    /// (basically "sample duration").
    // /// For VIRB datetime is also set.
    pub fn set_timedelta(
        &mut self,
        // t0: Option<&PrimitiveDateTime>, // VIRB re-implement later
        end: &Duration
    ) {
        // max index when enumerating windows(2)
        let max = self.len() - 2;

        let mut delta = Vec::new();

        // 1. Populate timestamp/duration/delta
        //    Can't iter_mut with .windows()?
        for (i, points) in self.points.windows(2).enumerate() {
            if let (Some(t1), Some(t2)) = (
                points.get(0).and_then(|p| p.timestamp()),
                points.get(1).and_then(|p| p.timestamp()),
            ) {
                delta.push(t2 - t1);
                // 0 indexed so for e.g. 10 points i max = 8 = 9 iterated windows of size 2
                if i == max {
                    delta.push(end.to_owned() - t2);
                }
            }
        }

        assert_eq!(self.points.len(), delta.len(), "Points' number of timespans differ from number of timestamps");

        // 2. Set deltas/sample duration,
        //    used as annotation length for a 'geotier'.
        for (point, duration) in self.iter_points_mut().zip(delta) {
            point.add_attribute(&GeoAttribute::Duration(duration));
        }
    }

    /// Downsample points. Latitude dependent downsampling.
    /// For 1000 points a `downsample_factor = 100` results in
    /// 10 points and so on.
    /// `min` is the minimum nuber of points left
    /// after downsampling.
    /// E.g. constructing a polyline requires a minimum of
    /// two points.
    /// At least one point will be returned regardless of `downsample_factor`.
    pub fn downsample(
        self,
        downsample_factor: usize,
        min: Option<usize>
    ) -> Self {
        Self {
            points: downsample_points(&self.points, downsample_factor, min),
            ..self
        }
    }

    /// Mutably downsample points. Latitude dependent downsampling.
    /// For 1000 points a `downsample_factor = 100` results in
    /// 10 points and so on.
    /// `min` is the minimum nuber of points left
    /// after downsampling.
    /// E.g. constructing a polyline requires a minimum of
    /// two points.
    /// At least one point will be returned regardless of `downsample_factor`.
    pub fn downsample_mut(
        &mut self,
        downsample_factor: usize,
        min: Option<usize>
    ) {
        self.points = downsample_points(&self.points, downsample_factor, min);
    }

    /// Reduces cluster into a single point.
    /// Returns either the latitude dependent average point for the cluster
    /// (weighted "center"), or the sequential mid-point.
    ///
    /// > Note: Prune on dilution of precision and satellite lock level (GoPro),
    /// > *before* averaging.
    pub fn reduce(
        &self,
        point_reduction_type: &PointReductionType,
    ) -> GeoPoint {
        match point_reduction_type {
            PointReductionType::Average => average_points(self.points()),
            PointReductionType::MidPoint => midpoint(self.points()),
        }

    }


    /// Returns all unique descriptions unordered.
    pub fn unique_descriptions(&self) -> HashSet<String> {
        self.iter_points()
            .filter_map(|point| Some(point.description()?.to_owned()))
            .collect()
    }

    // /// Consumes the cluster, sets point descriptions via ELAN tier,
    // /// and generates geometry shape according to type.
    // /// Input cluster should not be downsampled at this point.
    // pub fn eaf2geoshape(
    //     self,
    //     eaf: &Eaf,
    //     eaf_feature_tier_id: &str,
    //     geotype: &GeoType,
    //     downsample_factor: Option<usize>,
    // ) -> Result<GeoShape, GeoElanError> {
    //     let eaf_feature_tier = eaf.get_tier(eaf_feature_tier_id)
    //         .ok_or(GeoElanError::NoSuchTier(eaf_feature_tier_id.to_owned()))?;
    //     Ok(self.tier2geoshape(eaf_feature_tier, geotype, downsample_factor))
    // }

    // /// Consumes the cluster, sets point descriptions via ELAN tier,
    // /// and generates geometry shape according to type.
    // /// Input cluster should not be downsampled at this point.
    // pub fn tier2geoshape(
    //     self,
    //     eaf_feature_tier: &Tier,
    //     geotype: &GeoType,
    //     downsample_factor: Option<usize>,
    // ) -> GeoShape {
    //     let mut cluster = self;
    //     cluster.add_descriptions_from_tier(&eaf_feature_tier);
    //     cluster.to_geoshape(geotype, downsample_factor)
    // }

    /// Consumes the cluster and applies geometry type. Chunks points sequentially,
    /// according to description value (i.e. inherited ELAN annotation value).
    /// Thus, descriptions should be set before running this.
    ///
    /// Optionally downsamples after applying geometry.
    /// Points should be compartmentalised before downsampling,
    /// since otherwise marked points risk to be discarded,
    /// or downsamped points may inherit descriptions from multiple annotations.
    pub fn to_geoshape(
        self,
        eaf_feature_tier: Option<&Tier>,
        geotype: &GeoType,
        downsample_factor: Option<usize>,
    ) -> GeoShape {
        let mut cluster = self;
        if let Some(tier) = eaf_feature_tier {
            cluster.add_descriptions_from_tier(tier);
        }
        let downsample = downsample_factor.unwrap_or(1);
        match geotype {
            // Preserve all points as is
            GeoType::Point => GeoShape::Point {
                geotype: geotype.to_owned(),
                cluster: cluster.downsample(downsample, None),
            },
            // Preserve only points with description set
            GeoType::PointMarked => GeoShape::Point{
                geotype: geotype.to_owned(),
                cluster: cluster
                    .prune_no_description()
                    .downsample(downsample, None),
            },
            // Preserve only points with description set,
            // then reduce each cluster to a single point.
            // No downsampling should be done at any stage here.
            GeoType::PointMarkedSingle { reduction } => {
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                let cluster = cluster
                    .prune_no_description()
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                // let cluster = cluster
                //     .prune_no_description();
                // println!("GeoType::PointMarkedSingle prn {} pts", cluster.len());
                // println!("GeoType::PointMarkedSingle prn {} uniq descr", cluster.unique_descriptions().len());
                // for d in cluster.unique_descriptions().iter() {
                //     println!("{d:?}");
                // }
                // let cluster = cluster
                //     .group_reduce_by(
                //         descr_eq,
                //         reduction,
                //     );
                // println!("GeoType::PointMarkedSingle rdc {} pts", cluster.len());
                GeoShape::Point{
                    geotype: geotype.to_owned(),
                    cluster
                }
            },
            GeoType::LineString => {
                // println!("GeoType::LineString => Self::MultiLineString");
                let multicluster = cluster
                        .to_owned()
                        .group_by_description();
                // println!("LINESTRING {} lines | {} points",
                //     multicluster.len_clusters(),
                //     multicluster.len_points(),
                // );
                GeoShape::MultiLineString {
                    geotype: geotype.to_owned(),
                    multicluster: multicluster.downsample(downsample, Some(2))
                }
            },
            GeoType::LineStringMarked => {
                // println!("GeoType::LineStringMarked => Self::MultiLineString");
                let multicluster = cluster
                    .prune_no_description()
                    .group_by_description();
                // println!("MULTICLUSTER: {} clusters, {} points", multicluster.len_clusters(), multicluster.len_points());
                GeoShape::MultiLineString{
                    geotype: geotype.to_owned(),
                    multicluster: multicluster.downsample(downsample, Some(2))
                }
            },
            GeoType::Circle { radius, vertices, reduction } => {
                // create predicate that compares description values for two points
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                let cluster = cluster
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                let circles = cluster.circles(*radius, *vertices);
                GeoShape::Circle {
                    geotype: geotype.to_owned(),
                    center_points: cluster,
                    multicluster: circles
                }
            }
            GeoType::CircleMarked { radius, vertices, reduction } => {
                // create predicate that compares description values for two points
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                let cluster = cluster
                    .prune_no_description()
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                let circles = cluster.circles(*radius, *vertices);
                GeoShape::Circle {
                    geotype: geotype.to_owned(),
                    center_points: cluster,
                    multicluster: circles
                }
            },
        }
    }

    /// Simple check for polygon geometries.
    /// Returns `true` if the cluster contains
    /// at least three points (no check for uniqueness)
    /// and the first point in the sequence is
    /// equal to the last one.
    pub fn is_closed(&self) -> bool {
        self.len() > 2 && self.first() == self.last()
    }

    /// Duplicate first point and add it as last
    /// point. For preparing polygon shapes (circle option).
    pub fn close(&mut self) -> Result<(), GeoElanError> {
        // Add point if necessary
        if let (Some(first), Some(last)) = (self.first().cloned(), self.last().cloned())
            && first != last {
                self.add_point(&first);
        };
        // Ensure the cluster is "closed"
        if !self.is_closed() {
            return Err(GeoElanError::GeometrySizeError)
        }
        Ok(())
    }

    /// Generate circle polygons around
    /// each contained point.
    /// The cluster is usually distilled first
    /// to a few points representing ELAN-annotations.
    /// For raw GPS data the generated circles will overlap.
    pub fn circles(
        &self,
        radius: f64,
        vertices: u8,
    ) -> GeoMultiCluster {
        let (clusters, cluster_attributes): (Vec<_>, Vec<_>) = self
                .iter_points()
                .map(|p| {
                    let cluster = p.circle(radius, vertices);
                    let attributes = cluster.global_attributes().to_owned();
                    (cluster, attributes)
                })
                .collect();
        let global_attributes = GeoAttributes::average(&cluster_attributes);

        GeoMultiCluster {
            clusters,
            attributes: global_attributes,
        }
    }

    /// Generates a string with tab-separated
    /// rows with the shape `LATITUDE, LONGITUDE, ALTITUDE, MILLISECONDS`.
    pub fn to_tsv(
        &self,
    ) -> Result<String, GeoElanError> {
        // Generate TSV-string with four columns: x, y, z, time in seconds (float)
        self.iter_points()
            .map(|p| Ok(format!("{}\t{}\t{}\t{}\n",
                p.latitude(),
                p.longitude(),
                p.altitude().unwrap_or_default(),
                p.timetamp_ms().ok_or(GeoElanError::MissingTimestamp)?))
            )
            .collect()
    }

    /// Generates a string with tab-separated
    /// rows with the shape `ALTITUDE, MILLISECONDS`.
    pub fn altitude_to_tsv(
        &self,
    ) -> Result<String, GeoElanError> {
        // Generate TSV-string with two columns: dop, time in seconds (float)
        self.iter_points()
            .map(|p| Ok(format!("{}\t{}\n",
                p.altitude().ok_or(GeoElanError::MissingAttributeAltitude)?,
                p.timetamp_ms().ok_or(GeoElanError::MissingTimestamp)?))
            )
            .collect()
    }

    /// GoPro Only. Yields max f64 value for other devices.
    /// Generates a string with tab-separated
    /// rows with the shape `DILUTION-OF-PRECISION, MILLISECONDS`.
    pub fn dilution_of_precision_to_tsv(
        &self,
    ) -> Result<String, GeoElanError> {
        // Generate TSV-string with two columns: dop, time in seconds (float)
        self.iter_points()
            .map(|p| Ok(format!("{}\t{}\n",
                // p.dilution_of_precision().unwrap_or(f64::MAX),
                p.dilution_of_precision().ok_or(GeoElanError::MissingAttributeDilutionOfPrecision)?,
                p.timetamp_ms().ok_or(GeoElanError::MissingTimestamp)?))
            )
            .collect()
    }

    /// GoPro Only. Yields min u32 value for other devices.
    /// Generates a string with tab-separated
    /// rows with the shape `SATELLITE-LOCK-LEVEL, MILLISECONDS`.
    pub fn satellite_lock_level_to_tsv(
        &self,
    ) -> Result<String, GeoElanError> {
        // Generate TSV-string with two columns: lock, time in seconds (float)
        self.iter_points()
            // .inspect(|p| println!("LOCK: {:?}", p.satellite_lock_level()))
            .map(|p| Ok(format!("{}\t{}\n",
                // p.satellite_lock_level().map(|l| l as u32).unwrap_or(u32::MIN),
                p.satellite_lock_level().ok_or(GeoElanError::MissingAttributeSatelliteLockLevel)?,
                p.timetamp_ms().ok_or(GeoElanError::MissingTimestamp)?))
            )
            .collect()
    }

    /// Consumes the cluster and keeps points
    /// for which the predicate is `true`.
    pub fn filter_by(
        self,
        predicate: impl Fn(&GeoPoint) -> bool,
    ) -> Self {
        let mut cluster = self;
        cluster.points.retain(|p| predicate(p));
        cluster.attributes = GeoAttributes::average_from_points(&cluster.points);

        cluster
    }

    /// Group points into `GeoCluster`, according to given
    /// predicate such as e.g. comparing whether
    /// consecutive points have the same description attribute set
    /// (or not).
    pub fn group_by(
        &self,
        predicate: impl Fn(&GeoPoint, &GeoPoint) -> bool
    ) -> GeoMultiCluster {
        let mut multicluster = GeoMultiCluster::default();
        // should re-derive/average attributes after
        // chunking and setting clusters below instead?
        // if any zero sized clusters? (why would they be?)
        multicluster.attributes = self.attributes.to_owned();

        // Group points by predicate
        // (compares sequentially only, not across cluster),
        // then create GeoCluster from chunks.
        multicluster.clusters = self
            .points()
            .chunk_by(|p1, p2| predicate(p1, p2))
            .filter_map(|points| {
                // Skips zero sized clusters entirely (why would they be?)
                if points.is_empty() {
                    None
                } else {
                    let attributes = GeoAttributes::average_from_points(points);
                    // return error if duration not set or if set and zero?
                    // assert!(duration > Duration::ZERO, "Point's lifetime can not be zero.");
                    Some(Self {
                        points: points.to_owned(),
                        attributes
                    })
                }
            })
            .collect();

        multicluster
    }

    /// Groups points by given predicate,
    /// then reduces resulting point chunks to single points.
    /// (compares sequentially only, not across cluster).
    pub fn group_reduce_by(
        &self,
        grouping_predicate: impl Fn(&GeoPoint, &GeoPoint) -> bool,
        point_reduction_type: &PointReductionType,
    ) -> Self {
        let mut cluster = Self::default();

        cluster.points = self
            .points()
            .chunk_by(|p1, p2| grouping_predicate(p1, p2))
            .filter_map(|points| {
                // Skips zero sized clusters entirely (why would they be empty?)
                if points.is_empty() {
                    None
                } else {
                    let cls = GeoCluster::from_points(points);
                    // println!("CHUNKED CLUSTER {} pts", cls.len());
                    Some(cls.reduce(point_reduction_type))
                }
            })
            .collect();
        cluster.attributes = GeoAttributes::average_from_points(cluster.points());

        cluster
    }

    /// Prunes any point that does not
    /// have the decription attribute set.
    pub fn prune_no_description(self) -> Self {
        fn has_desc_attr_set(p: &GeoPoint) -> bool {
            p.description().is_some()
        }
        self.filter_by(has_desc_attr_set)
    }

    /// Groups points in clusters depending on
    /// whether consecutive points' descriptions
    /// are equal or not.
    pub fn group_by_description(&self) -> GeoMultiCluster {
        fn descr_eq(p1: &GeoPoint, p2: &GeoPoint) -> bool {
            p1.description() == p2.description()
        }
        self.group_by(descr_eq)
    }
}
