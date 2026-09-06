use std::{collections::HashSet, path::Path};

use eaf_rs::Tier;
use geojson::GeoJson;
use kml::KmlDocument;
use rusqlite_gpkg::{Gpkg, GpkgLayer};
use wkt::Wkt;

use crate::{
    GeoElanError,
    Source,
    eaf::eaf_annotation_values_from_cluster,
    geo::{
        GeoAttribute,
        GeoCluster,
        GeoMultiCluster,
        GeoPoint,
        GeoType,
        average_points,
        geojson_from_geoshape,
        geojson_write,
        geopackage_from_geoshape,
        geopackage_update_from_geoshape,
        geopackage_write,
        gpx::gpx_from_geoshape,
        gpx_write,
        kml_from_geoshape,
        kml_to_string,
        kml_write
    }
};

#[derive(Debug, Clone)]
pub enum GeoShape {
    /// Individal points.
    Point {
        geotype: GeoType,
        cluster: GeoCluster,
    },
    /// Circular polygons generated from center points.
    Circle {
        geotype: GeoType,
        /// Original points used for generating the circle.
        /// Used for GPX since its only geometry is points.
        center_points: GeoCluster,
        /// Vertice points
        multicluster: GeoMultiCluster,
    },
    /// Single, continuous linestring.
    LineString {
        geotype: GeoType,
        cluster: GeoCluster
    },
    /// Multiple linestrings.
    MultiLineString {
        geotype: GeoType,
        multicluster: GeoMultiCluster
    },
}

impl GeoShape {
    /// Generate geometry shape from point cluster.
    /// Geo type defaults to GeoType::Point if not set.
    /// Private method since the cluster:
    /// - Should NOT be downsampled.
    /// - SHOULD have descriptions added if relevant.
    pub fn from_cluster(
        cluster: &GeoCluster,
        geotype: Option<&GeoType>,
        downsample_factor: Option<usize>,
    ) -> Self {
        let downsample = downsample_factor.unwrap_or(1);
        let geotype = geotype
            .cloned()
            .unwrap_or_default();
        match &geotype {
            GeoType::Point => Self::Point {
                geotype: geotype.to_owned(),
                cluster: cluster
                    .to_owned()
                    .downsample(downsample, None)
            },
            GeoType::PointMarked => Self::Point {
                geotype: geotype.to_owned(),
                cluster: cluster
                    .to_owned()
                    .prune_no_description() // always prune before downsampling
                    .downsample(downsample, None)
            },
            GeoType::PointMarkedSingle { reduction } => {
                // predicate comparing description
                // for grouping into mulitple clusters
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                // downsample factor not used here since all
                // resulting point clusters are reduced to a single point.
                let cluster_filtered = cluster
                    .to_owned()
                    .prune_no_description()
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                Self::Point{
                    geotype: geotype.to_owned(),
                    cluster: cluster_filtered
                }
            },
            // GeoType::LineString => Self::LineString {
            //     geotype: geotype.to_owned(),
            //     cluster: cluster
            //         .to_owned()
            //         .downsample(downsample, Some(2))
            // },
            GeoType::LineString => {
                println!("GeoType::LineString => Self::MultiLineString");
                Self::MultiLineString {
                geotype: geotype.to_owned(),
                multicluster: cluster
                    .to_owned()
                    .group_by_description()
                    .downsample(downsample, Some(2))
            }},
            GeoType::LineStringMarked => {
                println!("GeoType::LineStringMarked => Self::MultiLineString");
                let multicluster = cluster
                    .to_owned()
                    .prune_no_description()
                    .group_by_description();
                Self::MultiLineString{
                    geotype: geotype.to_owned(),
                    multicluster: multicluster.downsample(downsample, Some(2))
                }
            },
            GeoType::Circle { radius, vertices, reduction } => {
                // predicate comparing description
                // for grouping into mulitple clusters
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                // group points and reduce groups to single points
                let cluster_reduced = cluster
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                let circles = cluster_reduced.circles(*radius, *vertices);
                Self::Circle {
                    geotype: geotype.to_owned(),
                    center_points: cluster_reduced,
                    multicluster: circles,
                }
            },
            GeoType::CircleMarked { radius, vertices, reduction } => {
                // predicate comparing description
                // for grouping into mulitple clusters
                let descr_eq = |p1: &GeoPoint, p2: &GeoPoint| p1.description() == p2.description();
                // prune points with no description,
                // group remaining points and reduce groups to single points
                let cluster_reduced = cluster
                    .to_owned()
                    .prune_no_description()
                    .group_reduce_by(
                        descr_eq,
                        reduction,
                    );
                let circles = cluster_reduced.circles(*radius, *vertices);
                Self::Circle {
                    geotype: geotype.to_owned(),
                    center_points: cluster_reduced,
                    multicluster: circles,
                }
            },
        }
    }

    pub fn geotype(&self) -> &GeoType {
        match self {
            GeoShape::Point { geotype, .. }
            | GeoShape::Circle { geotype, .. }
            | GeoShape::LineString { geotype, .. }
            | GeoShape::MultiLineString { geotype, .. } => geotype,
        }
    }

    pub fn first_point(&self) -> Option<&GeoPoint> {
        match self {
            GeoShape::Point { cluster, .. } => cluster.first(),
            GeoShape::Circle { multicluster, .. } => multicluster.first_point(),
            GeoShape::LineString { cluster, .. } => cluster.first(),
            GeoShape::MultiLineString { multicluster, .. } => multicluster.first_point(),
        }
    }

    pub fn last_point(&self) -> Option<&GeoPoint> {
        match self {
            GeoShape::Point { cluster, .. } => cluster.last(),
            GeoShape::Circle { multicluster, .. } => multicluster.last_point(),
            GeoShape::LineString { cluster, .. } => cluster.last(),
            GeoShape::MultiLineString { multicluster, .. } => multicluster.last_point(),
        }
    }

    /// Returns point shape.
    /// For exporting directly from `Source`.
    pub(crate) fn point_from_source_raw(
        source: &mut Source,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        downsample_factor: Option<usize>
    ) -> Result<Self, GeoElanError> {
        let cluster = source.geo(
            min_satellite_lock_level,
            max_dilution_of_precision,
        )?;
        Ok(Self::from_cluster(
            &cluster,
            Some(&GeoType::Point),
            downsample_factor
        ))
    }

    /// Returns line shape.
    /// For exporting directly from `Source`.
    pub(crate) fn line_from_source_raw(
        source: &mut Source,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        downsample_factor: Option<usize>
    ) -> Result<Self, GeoElanError> {
        let cluster = source.geo(
            min_satellite_lock_level,
            max_dilution_of_precision,
        )?;
        Ok(Self::from_cluster(
            &cluster,
            Some(&GeoType::LineString),
            downsample_factor
        ))
    }

    /// Generates geo shape from source.
    /// Defaults to geo type points if not set.
    /// Adds source basename as attribute
    /// which will be replaced by annotation/s if tier is set.
    pub(crate) fn from_source(
        source: &mut Source,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        geotype: Option<&GeoType>,
        eaf_feature_tier: Option<&Tier>,
        downsample_factor: Option<usize>
    ) -> Result<Self, GeoElanError> {
        let mut cluster = source.geo(
            min_satellite_lock_level,
            max_dilution_of_precision,
        )?;

        if let Some(name) = source.basename() {
            cluster.add_global_attribute(&GeoAttribute::Description(name));
        }

        if let Some(tier) = eaf_feature_tier {
            let geotype = geotype
                .ok_or(GeoElanError::GeoTypeNotSet)?;
            Ok(Self::from_feature_tier(
                &cluster,
                geotype,
                tier,
                downsample_factor
            ))
        } else {
            Ok(Self::from_cluster(
                &cluster,
                geotype,
                downsample_factor
            ))
        }
    }

    pub(crate) fn from_feature_tier(
        raw_cluster: &GeoCluster,
        geotype: &GeoType,
        eaf_feature_tier: &Tier,
        downsample_factor: Option<usize>
    ) -> Self {
        let cluster_annotated = raw_cluster
            .to_owned()
            .with_descriptions_from_tier(eaf_feature_tier);

        Self::from_cluster(
            &cluster_annotated,
            Some(geotype),
            downsample_factor
        )
    }

    /// Returns unique descriptions if set.
    pub fn descriptions(&self) -> HashSet<String>{
        match self {
            Self::Point{cluster, ..} => cluster
                .iter_points()
                .flat_map(|p| p.description().map(String::from))
                .collect(),
            Self::Circle{center_points, ..}  => center_points
                .iter_points()
                .flat_map(|p| p.description().map(String::from))
                .collect(),
            Self::LineString{cluster, ..} => cluster
                .iter_points()
                .flat_map(|p| p.description().map(String::from))
                .collect(),
            Self::MultiLineString{multicluster, ..} => multicluster
                .iter_points()
                .flat_map(|p| p.description().map(String::from))
                .collect(),
        }
    }

    pub fn global_description(&self) -> Option<&str> {
        match self {
            Self::Point{cluster, ..} => cluster.global_description(),
            Self::Circle{multicluster, ..} => multicluster.global_description(),
            Self::LineString{cluster, ..} => cluster.global_description(),
                Self::MultiLineString{multicluster, ..} => multicluster.global_description(),
        }
    }

    pub fn center(&self) -> GeoPoint {
        match self {
            GeoShape::Point { cluster, .. } => average_points(cluster.points()),
            GeoShape::Circle { center_points, .. } => average_points(center_points.points()),
            GeoShape::LineString { cluster, .. } => average_points(cluster.points()),
            GeoShape::MultiLineString { multicluster, .. } => average_points(&multicluster
                .iter_points()
                .cloned()
                .collect::<Vec<_>>()
            ),
        }
    }

    /// Returns distance covererd in kilometers.
    /// Note that for multi-clusters only summed distances for
    /// the underlying cluksters is returned,
    /// distance between clusters is discarded.
    pub fn distance(&self) -> f64 {
        match self {
            GeoShape::Point { cluster, .. } => cluster.distance(),
            GeoShape::Circle { center_points, .. } => center_points.distance(),
            GeoShape::LineString { cluster, .. } => cluster.distance(),
            GeoShape::MultiLineString { multicluster, .. } => multicluster
                .iter_clusters()
                .map(|c| c.distance())
                .sum(),
        }
    }

    /// Returns distance between the first and the last logged points,
    /// the way the bird flies.
    pub fn displacement(&self) -> f64 {
        match self {
            GeoShape::Point { cluster, .. } => cluster.displacement(),
            GeoShape::Circle { center_points, .. } => center_points.displacement(),
            GeoShape::LineString { cluster, .. } => cluster.displacement(),
            GeoShape::MultiLineString { multicluster, .. } => if let (Some(first), Some(last)) = (multicluster.first_point(), multicluster.last_point()) {
                first.distance_2d(last)
            } else {
                0.
            }
        }
    }

    pub fn is_point(&self) -> bool {
        self.geotype().is_point()
    }

    pub fn is_line(&self) -> bool {
        self.geotype().is_line()
    }

    pub fn is_marked(&self) -> bool {
        self.geotype().is_marked()
    }


    /// Returns total number of points.
    pub fn len_points(&self) -> usize {
        match self {
            Self::Point { cluster, .. } => cluster.len(),
            Self::Circle { multicluster, .. } => multicluster.len_points(),
            Self::LineString { cluster, .. } => cluster.len(),
            Self::MultiLineString { multicluster, .. } => multicluster.len_points(),
        }
    }

    /// Returns total number of clusters.
    pub fn len_clusters(&self) -> usize {
        match self {
            Self::Point { .. } => 1,
            Self::Circle { multicluster, .. } => multicluster.len_clusters(),
            Self::LineString { .. } => 1,
            Self::MultiLineString { multicluster, .. } => multicluster.len_clusters(),
        }
    }

    /// Returns total number of clusters.
    pub fn len_features(&self) -> usize {
        match self {
            Self::Point { cluster, .. } => cluster.len(),
            Self::Circle { multicluster, .. } => multicluster.len_clusters(),
            Self::LineString { .. } => 1, // single linestring
            Self::MultiLineString { multicluster, .. } => multicluster.len_clusters(), // multiple linestrings
        }
    }

    pub fn to_wkb_geometry_type(&self) -> rusqlite_gpkg::GeometryType {
        self.geotype().to_wkb_geometry_type()
    }

    pub fn to_wkt(&self) -> Result<Wkt<f64>, GeoElanError> {
        match self {
            Self::Point { cluster, .. } => cluster.wkt_multipoint_zm(), // should be individual points? not mnultipoint...or?
            Self::Circle { multicluster, .. } => multicluster.wkt_multipolygon_zm(),
            Self::LineString { cluster, .. } => cluster.wkt_linestring_zm(),
            Self::MultiLineString { multicluster, .. } => multicluster.wkt_multilinestring_zm(),
        }
    }

    pub fn to_wkt_geometry_type(&self) -> rusqlite_gpkg::GeometryType {
        match self {
            Self::Point { .. } => wkb::reader::GeometryType::MultiPoint, // should be Point...or?
            Self::Circle { .. } => wkb::reader::GeometryType::MultiPolygon,
            Self::LineString { .. } => wkb::reader::GeometryType::LineString,
            Self::MultiLineString { .. } => wkb::reader::GeometryType::MultiLineString,
        }
    }

    /// "Flattens" current geometry shape to a geo cluster.
    // pub fn as_geocluster(&self) -> Result<GeoCluster, GeoElanError> {
    pub fn as_geocluster(&self) -> GeoCluster {
        GeoCluster::from_geoshape(self)
    }

    /// Converts current geometry shape to ELAN annotation values
    /// (`Vec<(String, i64, i64)>`).
    /// Polygons raise error as they are closer to a single
    /// point and are not chronological point sequencies.
    pub fn to_eaf_annotation_values(&self) -> Result<Vec<(String, i64, i64)>, GeoElanError> {
        eaf_annotation_values_from_cluster(&self.as_geocluster())
    }

    /// Generates an ELAN tier from underlying point values.
    /// If no annotations can be generated (no points or shape is polygon)
    /// an error is raised.
    pub fn to_eaf_tier(&self, tier_id: &str) -> Result<Tier, GeoElanError> {
        let annotation_values = self.to_eaf_annotation_values()?;
        Ok(Tier::main_from_values(&annotation_values, tier_id, None)?)
    }

    pub fn geopackage(
        &self,
        layer_name: &str
    ) -> Result<Gpkg, GeoElanError> {
        geopackage_from_geoshape(
            self,
            layer_name
        )
    }

    pub fn geopackage_write(
        &self,
        layer_name: &str,
        path: &Path,
    ) -> Result<(), GeoElanError> {
        let geopackage = self.geopackage(layer_name)?;
        geopackage_write(&geopackage, path)
    }

    pub fn geopackage_open(
        &self,
        path: &Path,
    ) -> Result<Gpkg, GeoElanError> {
        Ok(Gpkg::open(path)?)
    }

    pub fn geopackage_layer(
        &self,
        path: &Path,
        layer_name: &str,
    ) -> Result<GpkgLayer, GeoElanError> {
        let gpkg = self.geopackage_open(path)?;
        Ok(gpkg.get_layer(layer_name)?)
    }

    pub fn geopackage_layers(
        &self,
        path: &Path,
    ) -> Result<Vec<String>, GeoElanError> {
        let gpkg = self.geopackage_open(path)?;
        Ok(gpkg.list_layers()?)
    }

    pub fn geopackage_update(
        &self,
        geopackage: &Gpkg,
        layer_name: &str
    ) -> Result<(), GeoElanError> {
        geopackage_update_from_geoshape(
            self,
            geopackage,
            layer_name
        )
    }

    pub fn geojson( // could also be updated?
        &self,
        index: bool
    ) -> GeoJson {
        geojson_from_geoshape(self,
            index
        )
    }

    pub fn geojson_string( // could also be updated?
        &self,
        index: bool
    ) -> Result<String, GeoElanError> {
        Ok(self.geojson(index).to_string_pretty()?)
    }

    pub fn geojson_write( // could also be updated?
        &self,
        index: bool,
        path: &Path,
    ) -> Result<(), GeoElanError> {
        let geojson = self.geojson(index);
        geojson_write(&geojson, path)
    }

    pub fn kml( // could also be updated?
        &self,
        name: Option<&str>,
        cdata: bool,
    ) -> KmlDocument {
        kml_from_geoshape(
            self,
            name,
            cdata
        )
    }

    pub fn kml_string( // could also be updated?
        &self,
        name: Option<&str>,
        cdata: bool,
    ) -> String {
        kml_to_string(&self.kml(name, cdata))
    }

    pub fn kml_write( // could also be updated?
        &self,
        name: Option<&str>,
        cdata: bool,
        path: &Path
    ) -> Result<(), GeoElanError> {
        let kml = self.kml(name, cdata);
        kml_write(&kml, path)
    }

    pub fn gpx(
        &self,
        name: Option<&str>,
        source_device: Option<&str>,
    ) -> gpx::Gpx { // could also be updated?
        gpx_from_geoshape(self, name, source_device)
    }

    pub fn gpx_write(
        &self,
        name: Option<&str>,
        source_device: Option<&str>,
        path: &Path,
    ) -> Result<(), GeoElanError> {
        let gpx = self.gpx(name, source_device);
        gpx_write(&gpx, path, false)
    }
}
