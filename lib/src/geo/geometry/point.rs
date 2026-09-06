use std::str::FromStr;
use eaf_rs::Annotation;
use gpmf_rs::GoProPoint;
use gpx::Waypoint;
use time::{Duration, OffsetDateTime, ext::NumericalDuration, macros::datetime};
use wkt::Wkt;

use crate::{GeoElanError, geo::{GeoAttribute, GeoAttributes, GeoCluster, SatelliteLockLevel, haversine}, support::offsetdatetime_from_string};

#[derive(Debug, Clone, PartialEq)]
pub struct GeoPoint {
    point: geo_types::Point<f64>,
    /// Unique attributes.
    /// Contains floats,
    /// hence the vec rather than hashset for now.
    attributes: GeoAttributes,
}

impl std::fmt::Display for GeoPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "  Latitude:    {:.6}
  Longitude:   {:.6}",
            self.latitude(),
            self.longitude(),
        )?;
        for attr in self.attributes().iter() {
            write!(f, "  {attr}")?;
        }
        Ok(())
    }
}

impl GeoPoint {
    pub fn new(
        latitude: f64,
        longitude: f64,
        attributes: &GeoAttributes,
    ) -> GeoPoint {
        Self {
            point: geo_types::Point::new(longitude, latitude),
            attributes: attributes.to_owned(),
        }
    }

    pub fn point(&self) -> &geo_types::Point {
        &self.point
    }

    pub fn new_with_lat_lon(
        &self,
        latitude: f64,
        longitude: f64
    ) -> Self {
        Self {
            point: geo_types::Point::new(
                longitude,
                latitude
            ),
            ..self.to_owned()
        }
    }

    /// New point from lat, lon, alt, datetime.
    pub fn from_lat_lon_alt_dt(
        latitude: f64,
        longitude: f64,
        altitude: f64,
        datetime: OffsetDateTime,
    ) -> Self {
        let point2d = geo_types::Point::new(longitude, latitude);
        let mut attributes = GeoAttributes::default();
        attributes.add_attribute(&GeoAttribute::Altitude(altitude));
        attributes.add_attribute(&GeoAttribute::DateTime(datetime));
        Self {
            point: point2d,
            attributes
        }
    }

    pub fn datetime_default() -> OffsetDateTime {
        datetime!(2000-01-01 0:00 +0)
    }

    pub fn attributes(&self) -> &GeoAttributes {
        &self.attributes
    }

    /// Adds attribute and prunes existing attribute of
    /// the same type if it exists.
    pub fn add_attribute(&mut self, attribute: &GeoAttribute) {
        self.attributes.add_attribute(attribute);
    }

    /// Adds attribute and returns the new point.
    pub fn with_attribute(self, attribute: &GeoAttribute) -> Self {
        let mut pt = self;
        pt.add_attribute(attribute);
        pt
    }

    /// Adds attribute and returns the new point.
    pub fn with_attributes(self, attributes: &GeoAttributes) -> Self {
        Self {
            attributes: attributes.to_owned(),
            ..self
        }
    }

    /// Adds a decription.
    /// If a description already exists,
    /// it will be replaced.
    pub fn add_desciption(&mut self, description: &str) {
        // Prune existing description.
        self.attributes.add_desciption(description);
    }

    pub fn latitude(&self) -> f64 {
        self.point.y()
    }

    pub fn longitude(&self) -> f64 {
        self.point.x()
    }

    pub fn altitude(&self) -> Option<f64> {
        self.attributes().altitude()
    }

    pub fn datetime(&self) -> Option<OffsetDateTime> {
        self.attributes().datetime()
    }

    /// Returns timestamp counting from start of e.g. video.
    pub fn timestamp(&self) -> Option<Duration> {
        self.attributes.timestamp()
    }

    /// Returns timestamp relative to video start in milliseconds.
    pub fn timetamp_ms(&self) -> Option<i64> {
        Some((self
            .timestamp()?
            .as_seconds_f64() * 1000.0
        ).trunc() as i64)
    }

    /// Returns timestamp relative to video start in seconds.
    pub fn timestamp_sec(&self) -> Option<f64> {
        Some(self.timestamp()?.as_seconds_f64())
    }

    /// The duration for which the point is "valid".
    /// I.e. if the GNSS module could not
    /// log a point this duration will extend.
    ///
    /// E.g. recent GoPro cameras log at 10Hz,
    /// so with ideal conditions duration should
    /// be equal to around 100ms.
    pub fn duration(&self) -> Option<Duration> {
        self.attributes.duration()
    }

    pub fn description(&self) -> Option<&str> {
        self.attributes.description()
    }

    /// GoPro only.
    /// Return dilution_of_precision f64::MIN to min to pass f64::MAX check
    pub fn dilution_of_precision(&self) -> Option<f64> {
        self.attributes.dilution_of_precision()
    }

    /// GoPro only.
    /// Return satellite_lock_level: u32::MAX to max to pass u32::MIN check
    pub fn satellite_lock_level(&self) -> Option<SatelliteLockLevel> {
        self.attributes.satellite_lock_level()
    }

    pub fn speed2d(&self) -> Option<f64> {
        self.attributes.speed2d()
    }

    pub fn speed3d(&self) -> Option<f64> {
        self.attributes.speed3d()
    }

    /// Returns the great circle 2D distance in kilometers.
    pub fn distance_2d(&self, other: &Self) -> f64 {
        haversine(
            self.latitude(),
            self.longitude(),
            other.latitude(),
            other.longitude(),
        )
    }

    /// Returns the great circle 3D distance in kilometers.
    pub fn distance_3d(&self, other: &Self) -> Option<f64> {
        let distance2d = self.distance_2d(other);
        let altitude_delta = (self.altitude()?
            - other.altitude()?).abs();
        let distance3d = (distance2d.powi(2) + altitude_delta.powi(2)).sqrt();
        Some(distance3d)
    }

    /// Returns the start and end time for the points
    /// "validity" relative to start of video.
    /// I.e. if the GNSS module could not
    /// log a point this timespan will extend.
    pub fn timespan(&self) -> Option<(Duration, Duration)> {
        let timestamp = self.timestamp()?;
        Some((timestamp, timestamp + self.duration()?))
    }

    /// Returns `true` if the timespan `start..=end` (inclusive range)
    /// intersects with the points "lifetime" (until the next point is logged).
    pub fn timespan_intersects(&self, start: Duration, end: Duration) -> bool {
        if let Some((self_start, self_end)) = self.timespan() {
            let range_self = self_start..=self_end;
            let range_other = start..=end;

            // assume ranges are well-formed: self_start <= self_end and other_start <= other_end
            // https://stackoverflow.com/questions/325933/determine-whether-two-date-ranges-overlap/325964#325964
            return range_self.start() <= range_other.end() && range_other.start() <= range_self.end()
        }
        false
    }

    pub fn as_geocluster(&self) -> GeoCluster {
        GeoCluster {
            points: vec![self.to_owned()],
            attributes: self.attributes.to_owned()
        }
    }

    /// Returns the "inner" (data) part of
    /// a WKT ZM representation as `"LON LAT ALT TIME"`.
    /// For e.g. generating linestrings, and polygons.
    pub fn wkt_inner(
        &self,
        relative_timestamp: Option<Duration>
    ) -> String {
        format!("{} {} {} {}",
            self.longitude(),
            self.latitude(),
            self.altitude().unwrap_or_default(),
            relative_timestamp.or(self.timestamp())
                .unwrap_or(Duration::ZERO).as_seconds_f64()
        )
    }

    /// Returns WKT point (`POINT ZM`, i.e. lon. lat, alt, time).
    pub fn wkt_point_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let wkt = Wkt::from_str(&format!("POINT ZM ({})",
            self.wkt_inner(None),
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    /// Generate a circle from point that acts as center,
    /// with a given radius and number of vertices.
    /// The cluster representing the polygon will inherit the attributes of
    /// the center point.
    pub fn circle(&self, radius: f64, vertices: u8) -> GeoCluster {
        let mut cluster = GeoCluster::default();
        cluster.attributes = self.attributes().to_owned();

        let pi = std::f64::consts::PI;
        let vertices = match vertices {
            i if i < 3 => 3,
            i => i,
        };

        // generate points around self as center
        let mut vertice_points = Vec::new();
        for i in 0..vertices {
            let angle = 2.0 * pi * i as f64 / vertices as f64;

            let dx = radius * angle.cos();
            let dy = radius * angle.sin();

            let lat = self.latitude() + (180_f64 / pi) * (dy / 6378137_f64);
            let lon = self.longitude()
                + (180_f64 / pi) * (dx / 6378137_f64) / (self.latitude() * pi / 180_f64).cos();

            let point = self
                .new_with_lat_lon(lat, lon)
                .with_attributes(self.attributes());
            vertice_points.push(point)
        }
        cluster.points = vertice_points;

        // Check validity before closing the polygon
        assert!(cluster.len() >= 3, "A polygon must consist of at least 3 vertices (points)");

        // Close the circle/polygon for KML/GeoJSON:
        // final point must be the same as the first one
        cluster.points.push(cluster.points[0].to_owned());

        cluster
    }

    pub fn from_annotation(annotation: &Annotation) -> Option<Self> {
        let text = annotation.value().to_string();
        let (timestamp, duration) = match annotation.timeslot_value() {
            (Some(t1), Some(t2)) => (t1.milliseconds(), (t2 - t1).milliseconds()),
            _ => return None,
        };
        let split = text
            // split LAT:55.791765;LON:13.501448;...
            .split(";")
            // split e.g. LAT:55.791765
            .filter_map(|spl| spl.split_once(":"))
            // keep 55.791765
            .map(|spl| spl.1) // TODO do unwrap_or here to get a "" on None?
            // [55.791765, 13.501448, 101.6, 2023-01-25 12:15:45.399]
            .collect::<Vec<_>>();
        let (lat, lon, alt, time) = match split.len() {
            4 => (
                split[0].parse::<f64>().ok()?,
                split[1].parse::<f64>().ok()?,
                split[2].parse::<f64>().ok()?,
                split[3].to_owned(),
            ),
            _ => return None,
        };

        println!("{lat}, {lon}, {alt}, {time}");

        let datetime = offsetdatetime_from_string(&time, None)
            .ok()?;

        let mut point = Self::from_lat_lon_alt_dt(
            lat,
            lon,
            alt,
            datetime
        );

        point.add_attribute(&GeoAttribute::RelativeTimeStamp(timestamp));
        point.add_attribute(&GeoAttribute::Duration(duration));

        Some(point)
    }
}

impl From<Waypoint> for GeoPoint {
    fn from(value: Waypoint) -> Self {
        let datetime = value.time
            .map(|t| OffsetDateTime::from(t));

        let mut pt = Self {
            point: value.point(),
            attributes: GeoAttributes::default(),
        };
        if let Some(dt) = datetime {
            pt.add_attribute(&GeoAttribute::DateTime(dt));
        }
        if let Some(speed) = value.speed {
            pt.add_attribute(&GeoAttribute::Speed2d(speed));
            pt.add_attribute(&GeoAttribute::Speed3d(speed));
        }
        if let Some(description) = value.description.as_deref() {
            pt.add_desciption(description);
        }
        // Satellite lock level if 2D or 3D
        match value.fix.as_ref() {
            Some(gpx::Fix::TwoDimensional) => pt.add_attribute(
                &GeoAttribute::SatelliteLockLevel(SatelliteLockLevel::Lock2d)
            ),
            Some(gpx::Fix::ThreeDimensional) => pt.add_attribute(
                &GeoAttribute::SatelliteLockLevel(SatelliteLockLevel::Lock3d)
            ),
            _ => ()
        };
        // Crappy way of distilling GPX DOP into single value...
        let mut dop = 0.;
        let mut dop_count = 0;
        if let Some(hdop) = value.hdop {
            dop += hdop;
            dop_count += 0;
        };
        if let Some(vdop) = value.vdop {
            dop += vdop;
            dop_count += 0;
        };
        if let Some(pdop) = value.pdop {
            dop += pdop;
            dop_count += 0;
        };
        if dop_count > 0 {
            pt.add_attribute(&GeoAttribute::DilutionOfPrecision(dop / dop_count as f64));
        }
        pt
    }
}

impl From<geo_types::Point> for GeoPoint {
    fn from(value: geo_types::Point) -> Self {
        Self {
            point: value,
            attributes: GeoAttributes::default()
        }
    }
}

impl From<&GeoPoint> for Waypoint {
    /// Converts the local `crate::Point` to `Gpx::Waypoint`.
    fn from(value: &GeoPoint) -> Waypoint {
        let gp = geo_types::Point::new(value.longitude(), value.latitude());
        let mut wp = Waypoint::new(gp);

        wp.elevation = value.altitude();
        wp.speed = value.speed2d();
        wp.time = value.datetime()
            .map(|dt| dt.into());
        wp.description = value.description().map(String::from);

        // other GPX fields:
        // name: todo!(), // use for ID?
        // geoidheight: todo!(), // compared to altitude/elevation?
        // Below fields only relevant for GoPro
        // fix: todo!(), //
        // hdop: todo!(), // can these be found somewhere? which is gopros dop type? horisontal, vertical or positional?
        // vdop: todo!(),
        // pdop: todo!(),

        wp
    }
}

impl From<GoProPoint> for GeoPoint {
    /// Convert a single GoPro point to the local `crate::Point`.
    fn from(point: GoProPoint) -> Self {
        let mut pt = Self {
            point: point.point(),
            attributes: GeoAttributes::default(),
        };
        pt.add_attribute(&GeoAttribute::Altitude(point.altitude));
        pt.add_attribute(&GeoAttribute::DateTime(point.datetime));
        pt.add_attribute(&GeoAttribute::Speed2d(point.speed2d));
        pt.add_attribute(&GeoAttribute::Speed3d(point.speed3d));
        pt.add_attribute(&GeoAttribute::DilutionOfPrecision(point.dop));
        pt.add_attribute(&GeoAttribute::SatelliteLockLevel(
            SatelliteLockLevel::from(point.fix)
        ));
        pt.add_attribute(&GeoAttribute::RelativeTimeStamp(point.timestamp));
        pt.add_attribute(&GeoAttribute::DateTime(point.datetime));

        pt
    }
}

impl From<insta_rs::Point> for GeoPoint {
    /// Convert a single insta360 point to the local `crate::Point`.
    fn from(value: insta_rs::Point) -> Self {
        let point2d = geo_types::Point::new(
            value.longitude,
            value.latitude,
        );
        let mut pt = Self {
            point: point2d,
            attributes: GeoAttributes::default(),
        };
        if let Ok(datetime) = value.datetime() {
            pt.add_attribute(&GeoAttribute::DateTime(datetime));
        }
        pt.add_attribute(&GeoAttribute::Altitude(value.altitude));
        pt.add_attribute(&GeoAttribute::Speed2d(value.speed));
        pt.add_attribute(&GeoAttribute::Speed3d(value.speed));
        pt.add_attribute(&GeoAttribute::RelativeTimeStamp(value.timestamp));
        pt.add_attribute(&GeoAttribute::Duration(value.duration));

        pt
    }
}

impl From<&Annotation> for GeoPoint {
    fn from(annotation: &Annotation) -> Self {
        let text = annotation.value().to_string();
        let (timestamp, duration) = match annotation.timeslot_value() {
            (Some(t1), Some(t2)) => (Some(t1.milliseconds()), Some((t2 - t1).milliseconds())),
            _ => (None, None),
        };
        let split = text
            // split LAT:55.791765;LON:13.501448;...
            .split(";")
            // split e.g. LAT:55.791765
            .filter_map(|spl| spl.split_once(":"))
            // keep 55.791765
            .map(|spl| spl.1) // TODO do unwrap_or here to get a "" on None?
            // [55.791765, 13.501448, 101.6, 2023-01-25 12:15:45.399]
            .collect::<Vec<_>>();
        let (lat, lon, alt, time) = match split.len() {
            4 => (
                split[0].parse::<f64>().unwrap_or_default(),
                split[1].parse::<f64>().unwrap_or_default(),
                split[2].parse::<f64>().unwrap_or_default(),
                split[3].to_owned(),
            ),
            _ => (
                f64::default(),
                f64::default(),
                f64::default(),
                String::default(),
            ),
        };

        let datetime = offsetdatetime_from_string(&time, None)
            .unwrap_or(Self::datetime_default());

        let mut point = Self::from_lat_lon_alt_dt(
            lat,
            lon,
            alt,
            datetime
        );

        if let Some(t) = timestamp {
            point.add_attribute(&GeoAttribute::RelativeTimeStamp(t));
        }
        if let Some(d) = duration {
            point.add_attribute(&GeoAttribute::Duration(d));
        }

        point
    }
}
