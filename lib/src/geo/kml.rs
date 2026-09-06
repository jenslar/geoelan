//! Generate KML.
//!
//! Currently very messy, specifically styles,
//! and need some cleaning up.

use rand::prelude::*;
use kml::{
    Kml,
    KmlDocument,
    types::{
        Coord, Element, LinearRing, Placemark, Point, Polygon
    },
};
use std::{collections::{HashMap, HashSet}, fs::File, io::Write, path::Path};

use crate::{GeoElanError, geo::{
    GeoCluster, GeoPoint, GeoShape, GeoType,
}};

pub fn kml_write(
    doc: &KmlDocument,
    path: &Path
) -> Result<(), GeoElanError> {
    let kml_string = kml_to_string(doc);
    let mut file = File::create_new(path)?;
    Ok(file.write_all(kml_string.as_bytes())?)
}

/// Serialize KML to a string.
pub fn kml_to_string(doc: &KmlDocument) -> String {
    vec![
        // Add XML declaration
        "<?xml version='1.0' encoding='utf-8'?>".to_owned(),
        Kml::KmlDocument(doc.to_owned()).to_string(),
    ]
    .join("")
}

/// Generate KML document from geometries in `element`
pub fn kml_from_placemarks(
    placemarks: &[Placemark],
    styles: &[Element]
) -> KmlDocument {
    // <kml ...> attributes
    let attr = HashMap::from([
        (
            "xmlns".to_owned(),
            "http://www.opengis.net/kml/2.2".to_owned(),
        ),
        (
            "xmlns:gx".to_owned(),
            "http://www.google.com/kml/ext/2.2".to_owned(),
        ),
    ]);

    let mut elements: Vec<Kml> = Vec::new();

    for style in styles.iter() {
        elements.push(Kml::Element(style.to_owned()))
    }

    for placemark in placemarks.iter() {
        elements.push(Kml::Placemark(placemark.to_owned()))
    }

    let doc = Kml::Document {
        attrs: HashMap::new(), // no attribs at this level
        elements,
    };

    KmlDocument {
        version: kml::KmlVersion::V22,
        attrs: attr,
        elements: vec![doc],
    }
}

pub fn kml_from_geoshape(
    geoshape: &GeoShape,
    name: Option<&str>,
    cdata: bool,
) -> KmlDocument {
    let style_map = kml_style_map_from_geoshape(geoshape);
    let styles = kml_styles(
        &style_map,
        geoshape.geotype()
    );
    let style_elements: Vec<Element> = styles
        .iter()
        .map(|s| s.to_element())
        .collect();
    let placemarks = kml_placemarks_from_geoshape(
        geoshape,
        name,
        &style_map,
        cdata
    );
    kml_from_placemarks(&placemarks, &style_elements)
}

pub fn kml_placemarks_from_geoshape(
    geoshape: &GeoShape,
    name: Option<&str>,
    style_map: &HashMap<String, (String, Rgba)>,
    cdata: bool,
) -> Vec<Placemark> {
    match geoshape {
        GeoShape::Point { cluster, .. } => cluster
            .iter_points()
            .enumerate()
            .map(|(i, point)| kml_placemark_point(
                point,
                Some(name.unwrap_or(&format!("{}", i+1))),
                cdata,
                style_map
            ))
            .collect(),
        GeoShape::Circle { multicluster, .. } => multicluster
            .iter_clusters()
            .enumerate()
            .map(|(i, cluster)| kml_placemark_polygon(
                cluster,
                Some(name.unwrap_or(&format!("{}", i+1))),
                cdata,
                style_map
            ))
            .collect(),
        GeoShape::LineString { cluster, .. } => vec![kml_placemark_linestring(
            cluster,
            name,
            cdata,
            style_map
        )],
        GeoShape::MultiLineString { multicluster, .. } => multicluster
            .iter_clusters()
            .enumerate()
            .map(|(i, cluster)| kml_placemark_linestring(
                cluster,
                Some(name.unwrap_or(&format!("{}", i+1))),
                cdata,
                style_map
            ))
            .collect(),
    }
}

fn kml_description_from_cluster(
    cluster: &GeoCluster,
    cdata: bool,
) -> Option<String> {
    let mut description = cluster
        .global_description()
        .map(String::from);
    if cdata && let Some(first) = cluster.first() {
        description = Some(kml_cdata(
            Some(first),
            cluster.last()
        ));
    };
    description
}

fn kml_description_from_point(
    point: &GeoPoint,
    cdata: bool,
) -> Option<String> {
    match cdata {
        true => Some(kml_cdata(Some(point), None)),
        false => point
            .description()
            .map(String::from),
    }
}

fn kml_timestamp(
    point_start: Option<&GeoPoint>,
    point_end: Option<&GeoPoint>,
) -> Element {
    let datetime_start = point_start
        .and_then(|point| point
            .datetime()
            .map(|dt| dt.to_string())
        );
    let datetime_end = point_end
        .and_then(|point| point
            .datetime()
            .map(|dt| dt.to_string())
        );
    let mut name = "TimeStamp".to_owned();
    let children = match datetime_end {
        Some(dt_end) => {
            name = "TimeSpan".to_owned();
            let mut start = Element::default();
            start.name = "begin".to_owned();
            start.content = datetime_start;
            let mut end = Element::default();
            end.name = "end".to_owned();
            end.content = Some(dt_end.to_string());

            vec![start, end]
        }
        None => vec![Element {
            name: "when".to_owned(),
            attrs: HashMap::new(),
            content: datetime_start,
            children: Vec::new(),
        }],
    };

    Element {
        name,
        attrs: HashMap::new(),
        content: None,
        children,
    }
}

pub fn kml_placemark_point(
    point: &GeoPoint,
    name: Option<&str>,
    cdata: bool,
    style_map: &HashMap<String, (String, Rgba)>,
) -> Placemark {
    let style_url = point.description()
        .and_then(|d| style_map.get(d))
        .map(|(id, _)| id.to_owned());
    Placemark {
        name: name.map(String::from),
        description: kml_description_from_point(point, cdata),
        geometry: Some(kml_geometry_point(point)),
        style_url,
        attrs: HashMap::new(),
        children: vec![kml_timestamp(Some(point), None)],
    }
}

pub fn kml_placemark_linestring(
    cluster: &GeoCluster,
    name: Option<&str>,
    cdata: bool,
    style_map: &HashMap<String, (String, Rgba)>,
) -> Placemark {
    let style_url = cluster.global_description()
        .and_then(|d| style_map.get(d))
        .map(|(id, _)| id.to_owned());
    Placemark {
        name: name.map(String::from),
        description: kml_description_from_cluster(cluster, cdata),
        geometry: Some(kml_geometry_linestring(cluster)),
        style_url: style_url.map(String::from),
        attrs: HashMap::new(),
        children: vec![kml_timestamp(cluster.first(), cluster.last())],
    }
}

pub fn kml_placemark_polygon(
    cluster: &GeoCluster,
    name: Option<&str>,
    cdata: bool,
    style_map: &HashMap<String, (String, Rgba)>,
) -> Placemark {
    let style_url = cluster.global_description()
        .and_then(|d| style_map.get(d))
        .map(|(id, _)| id.to_owned());
    Placemark {
        name: name.map(String::from),
        description: kml_description_from_cluster(cluster, cdata),
        geometry: Some(kml_geometry_polygon(cluster)),
        style_url,
        attrs: HashMap::new(),
        children: vec![kml_timestamp(cluster.first(), cluster.last())],
    }
}

/// KML point geometry
pub fn kml_geometry_point(
    point: &GeoPoint
) -> kml::types::Geometry {
    kml::types::Geometry::Point(Point::from(Coord::new(
        point.longitude(),
        point.latitude(),
        point.altitude()
    )))
}

/// KML line string geometry
pub fn kml_geometry_linestring(
    cluster: &GeoCluster,
) -> kml::types::Geometry {
    let coords: Vec<Coord> = cluster
        .iter_points()
        .map(|p| Coord::new(
            p.longitude(),
            p.latitude(),
            p.altitude()
        ))
        .collect();
    kml::types::Geometry::LineString(
        kml::types::LineString::from(coords)
    )
}


/// KML polygon geometry
pub fn kml_geometry_polygon(
    cluster: &GeoCluster
) -> kml::types::Geometry {
    // check if cluster is closed (should be)
    let first_point = match cluster.is_closed() {
        true => None,
        false => cluster.first(),
    };
    let mut coords: Vec<Coord> = cluster
        .iter_points()
        .map(|p| Coord::new(
            p.longitude(),
            p.latitude(),
            p.altitude()
        ))
        .collect();
    // close cluster if first_point.is_some()
    if let Some(first) = first_point {
        coords.push(
            Coord::new(
                first.longitude(),
                first.latitude(),
                first.altitude()
            )
        )
    }
    kml::types::Geometry::Polygon(
        Polygon::new(LinearRing::from(coords), Vec::new())
    )
}

/// For pop-up bubbles in Google Earth etc.
/// No explicit CDATA tag, since it currently is serialized with escapes,
/// but since KML allows for HTML with escaped characters,
/// and quick-xml escapes '<' etc, the CDATA tag shouldn't be needed.
/// Currently works in at least Google Earth Desktop.
pub fn kml_cdata(
    point_start: Option<&GeoPoint>,
    point_end: Option<&GeoPoint>
) -> String {
    if let Some(point_start) = point_start {
        let p_start = format!(
            "<tr><td>{} (lat, lon): {}, {}</td></tr>",
            if point_end.is_some() {
                "Coordinate, start"
            } else {
                "Coordinate"
            },
            point_start.latitude(),
            point_start.longitude()
        );
        let t_start = point_start
            .datetime()
            .map(|dt| format!(
                "<tr><td>{}: {}</td></tr>",
                if point_end.is_some() {
                    "Time, start"
                } else {
                    "Time"
                },
                dt.to_string()
            ))
            .unwrap_or("Not specified".to_owned());
        let p_end = point_end
            .map(|p| format!(
                "<tr><td>Coordinate, end (lat, lon): {}, {}</td></tr>",
                p.latitude(),
                p.longitude(),
            ));
        let t_end = point_end
            .and_then(|p| p.datetime())
            .map(|dt| format!(
                "<tr><td>Time, end: {}</td></tr>",
                dt.to_string()
            ));

        let mut content: Vec<String> = vec![
            "<table>".to_owned(),
            format!(
                "<tr><td>Description: {}</td></tr>",
                point_start
                    .description()
                    .unwrap_or("No description")
            ),
        ];

        content.push(p_start);
        if let Some(end) = p_end {
            content.push(end)
        }
        content.push(t_start);
        if let Some(end) = t_end {
            content.push(end)
        }

        content.push("</table>".to_owned());

        content.join("")
    } else {
        String::from("No description")
    }
}

pub fn kml_style_map_from_geoshape(
    geoshape: &GeoShape
) -> HashMap<String, (String, Rgba)> {
    kml_style_map_from_descriptions(&geoshape.descriptions())
}

pub fn kml_style_map_from_descriptions(
    unique_descriptions: &HashSet<String>
) -> HashMap<String, (String, Rgba)> {
    unique_descriptions
        .iter()
        .enumerate()
        .map(|(i, description)| (
            description.to_owned(),
            (format!("style{}", i + 1), Rgba::random(None)),
        ))
        .collect()
}

/// KML style URL element
fn kml_styleurl(id: &str) -> Element {
    Element {
        name: "styleUrl".to_owned(),
        attrs: HashMap::new(),
        content: Some(format!("#{id}")),
        children: Vec::new(),
    }
}

pub(crate) fn kml_styles(
    kml_style_map: &HashMap<String, (String, Rgba)>,
    geotype: &GeoType,
) -> Vec<KmlStyle> {
    let mut kml_styles: Vec<KmlStyle> = kml_style_map
        .iter()
        .map(|(_, (id, color))| kml_style(id, geotype, color))
        .collect();
    kml_styles.sort_by_key(|e| e.id.to_owned());

    kml_styles
}

/// KML style definition element
pub fn kml_style(
    id: &str,
    geotype: &GeoType,
    color: &Rgba
) -> KmlStyle {
    let mut kmlstyle = KmlStyle::default();
    kmlstyle.id = id.to_owned();

    match KmlGeoType::from_geotype(geotype) {
        KmlGeoType::Polygon => {
            let mut poly = KmlPolyStyle::default();
            poly.color = color.to_owned();

            // Set line style as well, since it will be used for poly lines
            let mut line = KmlLineStyle::default();
            line.width = 1.0;
            line.color = Rgba::white().with_alpha(40);

            kmlstyle.styles.push(KmlStyleType::KmlLineStyle(line));
            kmlstyle.styles.push(KmlStyleType::KmlPolyStyle(poly));
        }
        KmlGeoType::Line => {
            let mut line = KmlLineStyle::default();
            line.color = color.to_owned();

            kmlstyle.styles.push(KmlStyleType::KmlLineStyle(line));
        }
        KmlGeoType::Point => {
            ()
        }
    }

    kmlstyle
}

pub enum KmlGeoType {
    Point,
    Line,
    Polygon,
}

impl KmlGeoType {
    fn from_geotype(geotype: &GeoType) -> Self {
        match geotype {
            GeoType::Point
            | GeoType::PointMarked
            | GeoType::PointMarkedSingle { .. } => Self::Point,
            GeoType::LineString
            | GeoType::LineStringMarked => Self::Line,
            GeoType::Circle { .. }
            | GeoType::CircleMarked { .. } => Self::Polygon,
        }
    }
}

#[derive(Debug, Clone)]
pub enum KmlStyleType {
    // KmlIconStyle(KmlIconStyle),
    // KmlLabelStyle(KmlLabelStyle),
    KmlLineStyle(KmlLineStyle),
    KmlPolyStyle(KmlPolyStyle),
}

impl KmlStyleType {
    fn to_element(&self) -> Element {
        match &self {
            // Self::KmlIconStyle(s) => s.to_element(),
            // Self::KmlLabelStyle(s) => s.to_element(),
            Self::KmlLineStyle(style) => style.to_element(),
            Self::KmlPolyStyle(style) => style.to_element(),
        }
    }
}

#[derive(Debug)]
pub struct KmlStyle {
    pub id: String,
    pub styles: Vec<KmlStyleType>,
}

impl Default for KmlStyle {
    fn default() -> Self {
        Self {
            id: "defaultStyle".to_owned(),
            styles: Vec::new(),
        }
    }
}

impl KmlStyle {
    pub fn to_element(&self) -> Element {
        let mut element = Element::default();
        element.name = "Style".to_owned();
        element.attrs.insert(
            "id".to_owned(),
            self.id.to_owned()
        );

        for style in self.styles.iter() {
            element.children.push(style.to_element());
        }

        element
    }
}

// pub struct KmlStyles()

pub struct KmlIconStyle {
    pub color: Rgba,
    pub href: String, // <Icon><href>path</href></Icon>
    pub scale: f32,   // 1.0 = 100%
    pub heading: f32,
}

pub struct KmlLabelStyle {
    pub color: Rgba,
    /// Scale 1.0 = 100%
    pub scale: f32,
}

impl Default for KmlLabelStyle {
    fn default() -> Self {
        Self {
            color: Rgba::default(),
            scale: 1.0,
        }
    }
}

/// KML linstyle settings:
///
/// ```xml
/// <LineStyle id="ID">
///   <!-- inherited from ColorStyle -->
///   <color>ffffffff</color>                     <!-- kml:color -->
///   <colorMode>normal</colorMode>               <!-- colorModeEnum: normal or random -->
///   <!-- Below specific to LineStyle -->
///   <width>1</width>                            <!-- float -->
///   <gx:outerColor>ffffffff</gx:outerColor>     <!-- kml:color -->
///   <gx:outerWidth>0.0</gx:outerWidth>          <!-- float -->
///   <gx:physicalWidth>0.0</gx:physicalWidth>    <!-- float -->
///   <gx:labelVisibility>0</gx:labelVisibility>  <!-- boolean -->
/// </LineStyle>
/// ```
#[derive(Debug, Clone)]
pub struct KmlLineStyle {
    pub id: Option<String>,
    pub color: Rgba,
    pub color_mode: KmlColorMode,
    // Width in pixels
    pub width: f32,
    // pub outer_color: Option<Rgba>,
    // 0.0 - 1.0, proportion that uses `outer_color`
    // pub outer_width: Option<f32>,
    // pub physical_width: Option<f32>, // width in meters
}

impl Default for KmlLineStyle {
    fn default() -> Self {
        Self {
            id: None,
            color: Rgba::default(),
            color_mode: KmlColorMode::Normal,
            // outer_color: None,
            width: 4.0,
            // outer_width: None,
            // physical_width: None,
        }
    }
}

impl KmlLineStyle {
    pub fn to_element(&self) -> Element {
        let mut line_style = Element::default();
        line_style.name = "LineStyle".to_owned();

        if let Some(id) = &self.id {
            line_style.attrs.insert("id".to_owned(), id.to_owned());
        }

        let mut color = Element::default();
        color.name = "color".to_owned();
        color.content = Some(self.color.to_kml());
        line_style.children.push(color);

        let mut width = Element::default();
        width.name = "width".to_owned();
        width.content = Some(self.width.to_string());
        line_style.children.push(width);

        line_style
    }
}

#[derive(Debug, Clone)]
pub struct KmlPolyStyle {
    pub id: Option<String>,
    pub color: Rgba,
    pub color_mode: KmlColorMode,
    pub fill: bool,
    /// Uses line style for outline color.
    pub outline: bool,
}

impl Default for KmlPolyStyle {
    fn default() -> Self {
        Self {
            id: None,
            color: Rgba::default(),
            color_mode: KmlColorMode::Normal,
            fill: true,
            outline: true,
        }
    }
}

impl KmlPolyStyle {
    pub fn to_element(&self) -> Element {
        let mut poly_style = Element::default();
        poly_style.name = "PolyStyle".to_owned();

        if let Some(id) = &self.id {
            poly_style.attrs.insert("id".to_owned(), id.to_owned());
        }

        let mut color = Element::default();
        color.name = "color".to_owned();
        color.content = Some(self.color.to_kml());
        poly_style.children.push(color);

        let mut color_mode = Element::default();
        color_mode.name = "colorMode".to_owned();
        color_mode.content = Some(self.color_mode.to_string());
        poly_style.children.push(color_mode);

        let mut fill = Element::default();
        fill.name = "fill".to_owned();
        let fill_value = if self.fill == true { 1 } else { 0 };
        fill.content = Some(fill_value.to_string());
        poly_style.children.push(fill);

        let mut outline = Element::default();
        outline.name = "outline".to_owned();
        let outline_value = if self.outline == true { 1 } else { 0 };
        outline.content = Some(outline_value.to_string());
        poly_style.children.push(outline);

        poly_style
    }
}

#[derive(Debug, Clone)]
pub enum KmlColorMode {
    Normal,
    Random,
}

impl KmlColorMode {
    pub fn to_string(&self) -> String {
        match self {
            KmlColorMode::Normal => "normal".to_owned(),
            KmlColorMode::Random => "random".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
/// Rgba color. Red, green blue, alpha.
pub struct Rgba(u8, u8, u8, u8);

impl Default for Rgba {
    /// Default, solid white.
    fn default() -> Self {
        Rgba::white()
    }
}

impl Rgba {
    /// Generate hexadecimal string.
    pub fn to_hex(&self) -> String {
        format!(
            "{:02x?}{:02x?}{:02x?}{:02x?}",
            self.0, self.1, self.2, self.3
        )
    }

    /// Generate CSS style hexadecimal string, prefixed with `#`.
    pub fn to_css(&self) -> String {
        format!(
            "#{:02x?}{:02x?}{:02x?}{:02x?}",
            self.0, self.1, self.2, self.3
        )
    }

    /// Generate KML style hexadecimal string: alpha, blue, green, red.
    pub fn to_kml(&self) -> String {
        format!(
            // "{:02x?}{:02x?}{:02x?}{:02x?}",
            "{:02x}{:02x}{:02x}{:02x}",
            self.3, self.2, self.1, self.0
        )
    }

    /// Random color with optional transparency.
    pub fn random(alpha: Option<u8>) -> Self {
        let mut rng = rand::rng();
        let r = rng.random::<u8>();
        let g = rng.random::<u8>();
        let b = rng.random::<u8>();
        let a = alpha.unwrap_or(255);

        Rgba(r, g, b, a)
    }

    pub fn with_alpha(self, alpha: u8) -> Self {
        Rgba(self.0, self.1, self.2, alpha)
    }

    /// Solid red.
    pub fn red() -> Self {
        Rgba(255, 0, 0, 255)
    }

    /// Solid green.
    pub fn green() -> Self {
        Rgba(0, 255, 0, 255)
    }

    /// Solid blue.
    pub fn blue() -> Self {
        Rgba(0, 0, 255, 255)
    }

    /// Solid black.
    pub fn black() -> Self {
        Rgba(0, 0, 0, 255)
    }

    /// Solid white.
    pub fn white() -> Self {
        Rgba(255, 255, 255, 255)
    }
}
