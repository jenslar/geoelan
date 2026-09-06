use std::collections::BTreeMap;

use crate::geo::{GeoPoint, average_points, midpoint};

/// Point reduction method.
/// Average of the cluster or
/// sequential mid-point.
///
/// Averaging a path that twist and
/// turns into a single point may result
/// in a point outside of the traversed
/// path. The option is to use the
/// chronological mid-point/s
/// instead.
#[derive(Debug, Clone, PartialEq)]
pub enum PointReductionType {
    /// Do a latitude dependent
    /// average of the point
    /// cluster.
    Average,
    /// Use the sequential
    /// mid-point, or an average
    /// of the two mid-points
    /// if an even number of points.
    MidPoint
}

#[derive(Debug, Clone, Default, PartialEq)]
/// Output geometry types.
pub enum GeoType {
    /// Point.
    /// All points included.
    /// Those that intersect with an annotation
    /// timespan inherit the corresponding annotation value
    /// as description.
    #[default]
    Point,
    /// Point.
    /// Only points that intersect with an annotation
    /// timespan are included. These inherit the
    /// corresponding annotation value
    /// as description.
    PointMarked,
    /// Point.
    /// Points that intersect with an annotation
    /// timespan are reduced to a single point,
    /// that inherits the annotation value.
    PointMarkedSingle { reduction: PointReductionType },
    /// Continuous line string.
    /// All points included.
    /// Those that intersect with an annotation
    /// timespan inherit the corresponding annotation value
    /// as description.
    LineString,
    /// Multi line string.
    /// Only points that intersect with an annotation
    /// timespan are included for polyline generation.
    /// These inherit the corresponding annotation value
    /// as description.
    LineStringMarked,
    /// Polygon.
    /// Points that intersect with an annotation
    /// timespan are averaged to a single point,
    /// which inherits the annotation value. A circle is then generated
    /// around the averaged point
    /// using the `radius` and `vertices` values.
    /// I.e. point selection is exactly the same as for `PointMarkedSingle`,
    /// only representation differs.
    Circle {
        radius: f64,
        vertices: u8,
        reduction: PointReductionType
    },
    /// Polygon.
    /// Points that intersect with an annotation
    /// timespan are averaged to a single point,
    /// which inherits the annotation value. A circle is then generated
    /// around the averaged point
    /// using the `radius` and `vertices` values.
    /// I.e. point selection is exactly the same as for `PointMarkedSingle`,
    /// only representation differs.
    CircleMarked {
        radius: f64,
        vertices: u8,
        reduction: PointReductionType
    },
}

impl From<&str> for GeoType {
    fn from(value: &str) -> Self {
        match value {
            "p" | "point" => Self::Point,

            "pm" |"point-marked" => Self::PointMarked,

            "ps" | "point-single" // single point type defaults to midpoint reduction
            | "pms" | "point-marked-single" // single point type defaults to midpoint reduction
            | "psm" | "point-single-mid" | "point-single-midpoint" => Self::PointMarkedSingle {
                reduction: PointReductionType::MidPoint
            },

            "psa" | "point-single-avg" | "point-single-average" => Self::PointMarkedSingle {
                reduction: PointReductionType::Average
            },

            "l" | "line" => Self::LineString,

            "lm" | "line-marked" => Self::LineStringMarked,

            "c" | "circle" // single point type defaults to midpoint reduction
            | "cm" | "circle-mid"
            => Self::Circle {
                radius: 1.,
                vertices: 40,
                reduction: PointReductionType::MidPoint
            },

            "ca" | "circle-avg" | "circle-average" => Self::Circle {
                radius: 1.,
                vertices: 40,
                reduction: PointReductionType::Average
            },

            "cma" | "circle-marked-avg" | "circle-marked-average" => Self::CircleMarked {
                radius: 1.,
                vertices: 40,
                reduction: PointReductionType::Average
            },

            "cmm" | "circle-marked-mid" | "circle-marked-midpoint" => Self::CircleMarked {
                radius: 1.,
                vertices: 40,
                reduction: PointReductionType::MidPoint
            },

            // Use point for invalid input
            _ => Self::Point,
        }
    }
}

impl From<String> for GeoType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl GeoType {
    pub fn to_string(&self) -> String {
        match self {
            Self::Point { .. } => "point".to_owned(),
            Self::PointMarked { .. } => "point-marked".to_owned(),
            Self::PointMarkedSingle { .. } => "point-marked-single".to_owned(),
            Self::LineString { .. } => "line".to_owned(),
            Self::LineStringMarked { .. } => "line-marked".to_owned(),
            Self::Circle { .. } => "circle".to_owned(),
            Self::CircleMarked { .. } => "circle-marked".to_owned(),
        }
    }

    pub fn from_str(value: &str) -> GeoType {
        Self::from(value)
    }

    pub fn reduction_type(&self) -> Option<&PointReductionType> {
        match &self {
            Self::CircleMarked { radius: _, vertices: _, reduction } => Some(&reduction),
            Self::PointMarkedSingle { reduction } => Some(&reduction),
            _ => None
        }
    }

    /// Returns average or sequential mid-point
    pub fn reduce(&self, points: &[GeoPoint]) -> GeoPoint {
        match self {
            Self::PointMarkedSingle { reduction: PointReductionType::Average }
            | Self::Circle { radius: _, vertices: _, reduction: PointReductionType::Average }
            | Self::CircleMarked { radius: _, vertices: _, reduction: PointReductionType::Average } => average_points(points),
            Self::PointMarkedSingle { reduction: PointReductionType::MidPoint }
            | Self::Circle { radius: _, vertices: _, reduction: PointReductionType::MidPoint }
            | Self::CircleMarked { radius: _, vertices: _, reduction: PointReductionType::MidPoint } => midpoint(points),
            _ => average_points(points),
        }
    }

    /// Returns `true` if the geoemtry is
    /// either `Point` or `Circle` (`Circle`
    /// will result in `Point` output for GPX,
    /// since there is no polygon geometry).
    pub fn is_point(&self) -> bool {
        match self {
            Self::Point { .. }
            | Self::Circle { .. } => true,
            _ => false,
        }
    }

    /// Returns `true` if the geoemtry is any of the polyline options.
    pub fn is_line(&self) -> bool {
        match self {
            Self::LineString { .. }
            | Self::LineStringMarked { .. } => true,
            _ => false,
        }
    }

    /// "Flatten"/simplifies to either point or linestring.
    pub fn flatten(&self) -> GeoType {
        match self {
            Self::Point
            | Self::PointMarked
            | Self::PointMarkedSingle { .. }
            | Self::Circle { .. }
            | Self::CircleMarked { .. } => Self::Point,
            Self::LineString
            | Self::LineStringMarked => Self::LineString,
        }
    }

    pub fn is_marked(&self) -> bool {
        match self {
            Self::PointMarked { .. }
            | Self::PointMarkedSingle { .. }
            | Self::LineStringMarked { .. }
            | Self::CircleMarked { .. } => true,
            _ => false,
        }
    }

    /// Returns the equivalent `geo_types::Geometry`.
    pub fn to_wkb_geometry_type(&self) -> wkb::reader::GeometryType {
        // /// A WKB Point
        // Point,
        // /// A WKB LineString
        // LineString,
        // /// A WKB Polygon
        // Polygon,
        // /// A WKB MultiPoint
        // MultiPoint,
        // /// A WKB MultiLineString
        // MultiLineString,
        // /// A WKB MultiPolygon
        // MultiPolygon,
        // /// A WKB GeometryCollection
        // GeometryCollection,
        match self {
            Self::Point { .. }
            | Self::PointMarked { .. }
            | Self::PointMarkedSingle { .. } => wkb::reader::GeometryType::Point,
            Self::LineString { .. }
            | Self::LineStringMarked { .. } => wkb::reader::GeometryType::LineString,
            Self::Circle { .. }
            | Self::CircleMarked { .. } => wkb::reader::GeometryType::Polygon,
        }
    }

    pub fn as_slice() -> &'static [Self; 7] {
        &[
            Self::Point,
            Self::PointMarked,
            Self::PointMarkedSingle { reduction: PointReductionType::MidPoint },
            Self::LineString,
            Self::LineStringMarked,
            Self::Circle { radius: 1., vertices: 40, reduction: PointReductionType::MidPoint },
            Self::CircleMarked { radius: 1., vertices: 40, reduction: PointReductionType::MidPoint },
        ]
    }

    pub fn as_slice_no_circle() -> &'static [Self; 5] {
        &[
            Self::Point,
            Self::PointMarked,
            Self::PointMarkedSingle { reduction: PointReductionType::MidPoint },
            Self::LineString,
            Self::LineStringMarked,
        ]
    }

    pub fn as_map() -> BTreeMap<String, GeoType>{
        Self::as_slice()
            .iter()
            .map(|t| (t.to_string(), t.to_owned()))
            .collect()
    }

    pub fn as_map_no_circle() -> BTreeMap<String, GeoType>{
        Self::as_slice_no_circle()
            .iter()
            .map(|t| (t.to_string(), t.to_owned()))
            .collect()
    }
}
