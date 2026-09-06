use std::collections::HashSet;

use time::{Duration, OffsetDateTime};

use crate::geo::GeoPoint;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeoAttributes {
    attributes: Vec<GeoAttribute>
}

impl GeoAttributes {
    pub fn new(attributes: &[GeoAttribute]) -> Self {
        Self {
            attributes: attributes.to_owned(),
        }
    }

    pub fn average(attributes: &[Self]) -> GeoAttributes {
        let iter = attributes.iter();
        Self::average_from_iter(iter)
    }

    pub fn average_from_iter<'a>(attributes: impl Iterator<Item = &'a Self>) -> Self {
        // Altitudes
        let mut altitudes: Vec<f64> = Vec::new(); // concatenate if multiple unique ones...?
        // Join descriptions if multiple unique
        let mut descriptions: HashSet<&str> = HashSet::new(); // concatenate if multiple unique ones...?
        // Use summed duration, only add if not zero.
        let mut duration_total = Duration::ZERO;
        // Use smallest time stamp
        let mut relative_timestamps: Vec<Duration> = Vec::new();
        // Average value, f64 round, truncate then as u32 -> SatelliteLockLevel
        let mut satellite_lock_levels: Vec<f64> = Vec::new();
        // Average value
        let mut dilution_of_precisions: Vec<f64> = Vec::new();
        // Average value
        let mut speed2d: Vec<f64> = Vec::new();
        // Average value
        let mut speed3d: Vec<f64> = Vec::new();
        // Datetime
        let mut datetimes: Vec<OffsetDateTime> = Vec::new();

        attributes
            .flat_map(|a| a.as_slice())
            .for_each(|attribute| {
                match attribute {
                    GeoAttribute::Altitude(alt) => altitudes.push(*alt),
                    GeoAttribute::Description(desc) => {descriptions.insert(desc.as_str());},
                    GeoAttribute::Duration(duration) => duration_total += *duration,
                    GeoAttribute::RelativeTimeStamp(duration) => relative_timestamps.push(*duration),
                    GeoAttribute::DateTime(dt) => datetimes.push(dt.to_owned()),
                    GeoAttribute::SatelliteLockLevel(satellite_lock_level) => satellite_lock_levels.push(satellite_lock_level.as_f64()),
                    GeoAttribute::DilutionOfPrecision(dop) => dilution_of_precisions.push(*dop),
                    GeoAttribute::Speed2d(sp2d) => speed2d.push(*sp2d),
                    GeoAttribute::Speed3d(sp3d) => speed3d.push(*sp3d),
                };
            });

        let mut attributes: Vec<GeoAttribute> = Vec::new();

        if altitudes.len() > 0 {
            let avg = (altitudes.iter().sum::<f64>() / altitudes.len() as f64).round();
            attributes.push(GeoAttribute::Altitude(avg));
        }
        if !descriptions.is_empty() {
            attributes.push(GeoAttribute::Description(descriptions.into_iter().collect::<Vec<_>>().join(";")));
        }
        // Represents timespan of all points so kept as is
        if duration_total > Duration::ZERO {
            attributes.push(GeoAttribute::Duration(duration_total));
        }
        // Use first (i.e. smallest) timestamp
        if let Some(min) = relative_timestamps.into_iter().min() {
            attributes.push(GeoAttribute::RelativeTimeStamp(min))
        };
        // Use first (i.e. earliest) datetime
        if let Some(min) = datetimes.into_iter().min() {
            attributes.push(GeoAttribute::DateTime(min))
        }
        if satellite_lock_levels.len() > 0 {
            // Note that this is rounded UP, in case of e.g. a mix of 2D and 3D levels, with fewer 2D than 3D levels.
            let avg = (satellite_lock_levels.iter().sum::<f64>() / satellite_lock_levels.len() as f64).round();
            attributes.push(GeoAttribute::satellite_lock_level_from_f64(avg))
        }
        if dilution_of_precisions.len() > 0 {
            let avg = (dilution_of_precisions.iter().sum::<f64>() / dilution_of_precisions.len() as f64).round();
            attributes.push(GeoAttribute::DilutionOfPrecision(avg));
        }
        if speed2d.len() > 0 {
            let avg = (speed2d.iter().sum::<f64>() / speed2d.len() as f64).round();
            attributes.push(GeoAttribute::Speed2d(avg))
        }
        if speed3d.len() > 0 {
            let avg = (speed3d.iter().sum::<f64>() / speed3d.len() as f64).round();
            attributes.push(GeoAttribute::Speed3d(avg))
        }

        Self {
            attributes
        }
    }

    /// Returns "averaged" attribute set for the points.
    /// For some attribute types only the first point's will be used,
    /// since averaging makes no sense or is incorrect, others can be averaged (dop, speed).
    /// Descriptions will be joined if there are multiple unique ones.
    pub fn average_from_points(points: &[GeoPoint]) -> Self {
        let iter = points
            .iter().map(|p| p.attributes());
        Self::average_from_iter(iter)
    }

    pub fn len(&self) -> usize {
        self.attributes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.attributes.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &GeoAttribute> {
        self.attributes.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut GeoAttribute> {
        self.attributes.iter_mut()
    }

    pub fn into_iter(self) -> impl Iterator<Item = GeoAttribute> {
        self.attributes.into_iter()
    }

    pub fn as_slice(&self) -> &[GeoAttribute] {
        &self.attributes
    }

    /// Adds attribute and prunes existing attribute of
    /// the same type if it exists.
    pub fn add_attribute(&mut self, attribute: &GeoAttribute) {
        self.prune_attribute_type(attribute);
        self.attributes.push(attribute.to_owned());
    }

    /// Adds attribute and returns the new point.
    pub fn with_attribute(self, attribute: &GeoAttribute) -> Self {
        let mut pt = self;
        pt.add_attribute(attribute);
        pt
    }

    /// Returns `true` if the two `GeoAttribute`s have the same
    /// member type but ignore the inner value, e.g. comparing
    /// two satellite lock levels alway return `true`, even if
    /// one represent 2D lock and the other 3D lock.
    pub fn has_attribute_type(&self, attribute: &GeoAttribute) -> bool {
        self.attributes
            .iter()
            .any(|a| a.has_same_type(attribute))
    }

    /// Removes attributes with the same type as specified `attribute`.
    /// E.g. if an attribute that represents lock level already exists,
    /// it will be pruned if `attribute` also represents satellite lock level.
    pub fn prune_attribute_type(&mut self, attribute: &GeoAttribute) {
        self.attributes
            .retain(|a| !a.has_same_type(attribute));
    }

    /// Adds a decription.
    /// If a description already exists,
    /// it will be replaced.
    pub fn add_desciption(&mut self, description: &str) {
        // Prune existing description.
        self.attributes.retain(|a| !matches!(
            a, GeoAttribute::Description(_)
        ));
        self.add_attribute(&GeoAttribute::Description(description.to_owned()));
    }

    /// Returns timestamp counting from start of e.g. video.
    pub fn timestamp(&self) -> Option<Duration> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::RelativeTimeStamp(_)))?
            .into()
    }

    /// Returns UTC OffsetDateTime counting from start of e.g. video.
    pub fn datetime(&self) -> Option<OffsetDateTime> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::DateTime(_)))?
            .into()
    }

    pub fn altitude(&self) -> Option<f64> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::Altitude(_)))?
            .into()
    }

    /// The duration for which the geometry is "valid"
    /// (e.g, time span between logged points). For a point
    /// cluster (linestring, polygon) duration will extend
    /// beyond the time stamp of the last chronological point.
    ///
    /// E.g. recent GoPro cameras log at 10Hz,
    /// so with ideal conditions duration for a single
    /// point should be equal to around 100ms.
    pub fn duration(&self) -> Option<Duration> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::Duration(_)))?
            .into()
    }

    pub fn description(&self) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::Description(_)))?
            .into()
    }

    /// GoPro only.
    /// Return dilution_of_precision f64::MIN to min to pass f64::MAX check
    pub fn dilution_of_precision(&self) -> Option<f64> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::DilutionOfPrecision(_)))?
            .into()
    }

    /// GoPro only.
    /// Return satellite_lock_level: u32::MAX to max to pass u32::MIN check
    pub fn satellite_lock_level(&self) -> Option<SatelliteLockLevel> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::SatelliteLockLevel(_)))?
            .into()
    }

    pub fn speed2d(&self) -> Option<f64> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::Speed2d(_)))?
            .into()
    }

    pub fn speed3d(&self) -> Option<f64> {
        self.attributes
            .iter()
            .find(|a| matches!(a, GeoAttribute::Speed3d(_)))?
            .into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GeoAttribute {
    /// Altitude in meters.
    Altitude(f64),
    /// Description for the geometry.
    Description(String),
    /// Duration for the geometry.
    /// E.g. if a `GeoPoint` it represents the timespan
    /// until next logged point - the time this location is "valid".
    Duration(Duration),
    /// Time since start of e.g. video.
    /// Synchronisation time.
    RelativeTimeStamp(Duration),
    /// UTC OffsetDateTime
    DateTime(OffsetDateTime),
    /// GoPro only.
    /// Satellite lock level:
    /// - 0 = no lock
    /// - 2 = 2D lock
    /// - 3 = 3D lock
    SatelliteLockLevel(SatelliteLockLevel),
    /// GoPro only.
    /// Dilution of precision.
    /// Ideally < 5.0.
    DilutionOfPrecision(f64),
    /// Scalar 3D spped.
    Speed2d(f64),
    /// Scalar 2D spped.
    Speed3d(f64),
}

impl std::fmt::Display for GeoAttribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Altitude(alt) => write!(f, "  Altitude:  {alt}"),
            Self::Description(desc) => write!(f, "  Description: {desc}"),
            Self::Duration(duration) => write!(f, "  Duration:    {duration}"),
            Self::RelativeTimeStamp(duration) => write!(f, "  Time stamp:  {duration}"),
            Self::DateTime(datetime) => write!(f, "  Datetime:  {}", datetime.to_string()),
            Self::SatelliteLockLevel(satellite_lock_level) => write!(f, "  Lock level:  {satellite_lock_level}"),
            Self::DilutionOfPrecision(dop) => write!(f, "  DOP:         {dop}"),
            Self::Speed2d(sp2d) => write!(f, "  Speed (2D):  {sp2d}"),
            Self::Speed3d(sp3d) => write!(f, "  Speed (3D):  {sp3d}"),
        }
    }
}

impl Into<Option<Duration>> for &GeoAttribute {
    fn into(self) -> Option<Duration> {
        match self {
            GeoAttribute::Duration(value)
            | GeoAttribute::RelativeTimeStamp(value) => Some(*value),
            _ => None,
        }
    }
}

impl <'a>Into<Option<&'a str>> for &'a GeoAttribute {
    fn into(self) -> Option<&'a str> {
        match self {
            GeoAttribute::Description(value) => Some(value.as_str()),
            _ => None,
        }
    }
}

impl Into<Option<f64>> for &GeoAttribute {
    fn into(self) -> Option<f64> {
        match self {
            GeoAttribute::DilutionOfPrecision(value)
            | GeoAttribute::Altitude(value)
            | GeoAttribute::Speed2d(value)
            | GeoAttribute::Speed3d(value) => Some(*value),
            GeoAttribute::Duration(duration)
            | GeoAttribute::RelativeTimeStamp(duration) => Some(duration.as_seconds_f64()),
            GeoAttribute::SatelliteLockLevel(level) => Some(level.as_f64()),
            _ => None,
        }
    }
}

impl Into<Option<u32>> for &GeoAttribute {
    fn into(self) -> Option<u32> {
        match self {
            GeoAttribute::SatelliteLockLevel(value) => Some(*value as u32),
            _ => None,
        }
    }
}

impl Into<Option<SatelliteLockLevel>> for &GeoAttribute {
    fn into(self) -> Option<SatelliteLockLevel> {
        match self {
            GeoAttribute::SatelliteLockLevel(value) => Some(*value),
            _ => None,
        }
    }
}

impl Into<Option<OffsetDateTime>> for &GeoAttribute {
    fn into(self) -> Option<OffsetDateTime> {
        match self {
            GeoAttribute::DateTime(value) => Some(*value),
            _ => None,
        }
    }
}

impl GeoAttribute {
    /// Attempts to return a `f64` (time values represent seconds).
    pub fn as_f64(&self) -> Option<f64>{
        match self {
            GeoAttribute::Altitude(alt) => Some(*alt),
            GeoAttribute::Description(_) => None,
            GeoAttribute::Duration(duration) => Some(duration.as_seconds_f64()),
            GeoAttribute::RelativeTimeStamp(duration) => Some(duration.as_seconds_f64()),
            GeoAttribute::DateTime(_) => None,
            GeoAttribute::SatelliteLockLevel(satellite_lock_level) => Some(satellite_lock_level.as_f64()),
            GeoAttribute::DilutionOfPrecision(dop) => Some(*dop),
            GeoAttribute::Speed2d(sp) => Some(*sp),
            GeoAttribute::Speed3d(sp) => Some(*sp),
        }
    }

    pub fn satellite_lock_level_from_u32(level: u32) -> Self {
        Self::SatelliteLockLevel(SatelliteLockLevel::from(level))
    }

    /// Converts `f64` to satellite lock level. Note that
    /// the value will be rounded UP.
    pub fn satellite_lock_level_from_f64(level: f64) -> Self {
        Self::SatelliteLockLevel(SatelliteLockLevel::from_f64(level))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd)]
#[repr(u32)] // same as GoPro GPMF representation
pub enum SatelliteLockLevel {
    #[default]
    None = 0,
    Lock2d = 2,
    Lock3d = 3,
}

impl Ord for SatelliteLockLevel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (*self as u32).cmp(&(*other as u32))
    }
}

impl std::fmt::Display for SatelliteLockLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SatelliteLockLevel::None => write!(f, "None"),
            SatelliteLockLevel::Lock2d => write!(f, "2D"),
            SatelliteLockLevel::Lock3d => write!(f, "3D"),
        }
    }
}

impl From<u32> for SatelliteLockLevel {
    /// Values other than 2, or 3
    /// are returned as no lock (`SatelliteLockLevel::None`).
    fn from(value: u32) -> Self {
        match value {
            2 => Self::Lock2d,
            3 => Self::Lock3d,
            _ => Self::None,
        }
    }
}

impl SatelliteLockLevel {
    /// Returns level as a float.
    pub fn as_f64(&self) -> f64 {
        f64::from(*self as u32)
    }

    /// Converts `f64` to level.
    /// Note that the value is rounded UP.
    /// Note: Casting float as int saturates
    /// as of Rust v1.45: https://blog.rust-lang.org/2020/07/16/Rust-1.45.0/
    pub fn from_f64(value: f64) -> Self {
        let lock = value.round() as u32;
        Self::from(lock)
    }
}

impl GeoAttribute {
    /// Returns `true` if the memeber type same, but ignores
    /// the inner value.
    ///
    /// E.g. this method returns `true` when comparing
    /// `GeoAttribute::Description("Some text")`
    /// and
    /// `GeoAttribute::Description("Different text")`.
    ///
    /// See: https://doc.rust-lang.org/std/mem/fn.discriminant.html
    pub(crate) fn has_same_type(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
