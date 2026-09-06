//! Generate GeoJSON files according to `geoelan_lib::geo::Geometry` style.

use std::{fs::File, io::Write, path::Path};

use geojson::{Feature, FeatureCollection, GeoJson, Geometry, GeometryValue, Position, feature::Id};
use serde_json::{to_value, Map, Number};

use crate::{GeoElanError, geo::{GeoCluster, GeoPoint, GeoShape}};

pub fn geojson_write(
    geojson: &GeoJson,
    path: &Path,
) -> Result<(), GeoElanError> {
    let geojson_string = geojson
        .to_owned()
        .to_string_pretty()?;
    let mut file = File::create_new(path)?;
    Ok(file.write_all(geojson_string.as_bytes())?)
}

pub fn geojson_from_geoshape(
    geoshape: &GeoShape,
    index: bool,
) -> GeoJson {
    let features = geojson_features_from_geoshape(
        geoshape,
        index
    );
    geojson_from_features(&features)
}

pub fn geojson_from_features(features: &[Feature]) -> GeoJson {
    let collection = FeatureCollection {
        bbox: None,
        features: features.to_owned(),
        foreign_members: None,
    };

    GeoJson::FeatureCollection(collection)
}

pub fn geojson_features_from_geoshape(
    geoshape: &GeoShape,
    index: bool,
) -> Vec<Feature> {
    match geoshape {
        GeoShape::Point { cluster, .. } => cluster
            .iter_points()
            .enumerate()
            .map(|(i, point)| geojson_feature_point(
                point,
                if index {Some(i+1)} else {None},
            ))
            .collect(),
        GeoShape::Circle { multicluster, .. } => multicluster
            .iter_clusters()
            .enumerate()
            .map(|(i, cluster)| geojson_feature_polygon(
                cluster,
                if index {Some(i+1)} else {None},
            ))
            .collect(),
        GeoShape::LineString { cluster, .. } => vec![geojson_feature_linestring(
            cluster,
            if index {Some(2)} else {None},
        )],
        GeoShape::MultiLineString { multicluster, .. } => multicluster
            .iter_clusters()
            .enumerate()
            .map(|(i, cluster)| geojson_feature_linestring(
                cluster,
                if index {Some(i+1)} else {None},
            ))
            .collect(),
    }
}

/// Generate GeoJSON point geometry.
pub fn geojson_geometry_point(point: &GeoPoint) -> Geometry {
    Geometry::new(GeometryValue::Point {
        coordinates: Position::from(vec![
            point.longitude(),
            point.latitude(),
            point.altitude().unwrap_or_default()
        ])
    })
}

/// Generate GeoJSON multipoint geometry.
/// Mostly for generating from raw, un-annotated data.
pub fn geojson_geometry_multipoint(
    cluster: &GeoCluster) -> Geometry {
    Geometry::new(GeometryValue::MultiPoint {
        coordinates: cluster
            .iter_points()
            .map(|point| Position::from(vec![
                point.longitude(),
                point.latitude(),
                point.altitude().unwrap_or_default(),
            ]))
            .collect(),
    })
}

/// Generate GeoJSON linestring geometry.
pub fn geojson_geometry_linestring(cluster: &GeoCluster) -> Geometry {
    Geometry::new(GeometryValue::LineString {
        coordinates: cluster
            .iter_points()
            .map(|p| Position::from(vec![
                p.longitude(),
                p.latitude(),
                p.altitude().unwrap_or_default()
            ]))
            .collect()
    })
}

/// Generate GeoJSON polygon geometry.
pub fn geojson_geometry_polygon(cluster: &GeoCluster) -> Geometry {
    Geometry::new(GeometryValue::Polygon {
        coordinates: vec![
            cluster
                .iter_points()
                .map(|p| Position::from(vec![p.longitude().to_owned(), p.latitude().to_owned()]))
                .collect(),
            // Vec::new() // inner, not needed?
        ]
    })
}

/// Generate GeoJSON point feature.
pub fn geojson_feature_point(
    point: &GeoPoint,
    id: Option<usize>
) -> Feature {
    let fake_cluster = GeoCluster::from_points(
        &[point.to_owned()]
    );
    Feature {
        bbox: None,
        geometry: Some(geojson_geometry_point(point)),
        id: id.map(geojson_id),
        properties: Some(geojson_properties_from_cluster(&fake_cluster)),
        foreign_members: None,
    }
}

/// Generate GeoJSON multipoint feature.
/// Mostly for generating from raw, un-annotated data.
pub fn geojson_feature_multipoint(
    cluster: &GeoCluster,
    id: Option<usize>
) -> Feature {
    Feature {
        bbox: None,
        geometry: Some(geojson_geometry_multipoint(cluster)),
        id: id.map(geojson_id),
        properties: Some(geojson_properties_from_cluster(cluster)),
        foreign_members: None,
    }
}

/// Generate GeoJSON linestring feature.
pub fn geojson_feature_linestring(
    cluster: &GeoCluster,
    id: Option<usize>
) -> Feature {
    Feature {
        bbox: None,
        geometry: Some(geojson_geometry_linestring(cluster)),
        id: id.map(geojson_id),
        properties: Some(geojson_properties_from_cluster(cluster)),
        foreign_members: None,
    }
}

/// Generate GeoJSON polygon feature.
pub fn geojson_feature_polygon(
    cluster: &GeoCluster,
    id: Option<usize>
) -> Feature {
    Feature {
        bbox: None,
        geometry: Some(geojson_geometry_polygon(cluster)),
        id: id.map(geojson_id),
        properties: Some(geojson_properties_from_cluster(cluster)),
        foreign_members: None,
    }

}

/// Generate GeoJSON properties from point attributes.
fn geojson_properties_from_cluster(
    cluster: &GeoCluster
) -> Map<String, serde_json::Value> {
    let mut properties = Map::new();

    if let Some(descr) = cluster.global_description() {
        properties.insert(String::from("description"), to_value(descr).unwrap());
    }

    // Timestamps in milliseconds, relative to video start
    if let Some(ts) = cluster.timestamp_start() {
        let name = if cluster.len() > 1 {
            "timestamp_start"
        } else {
            "timestamp"
        };
        properties.insert(
            String::from(name),
            to_value((ts.as_seconds_f64() * 1000.0) as i64).unwrap(),
        );
    }
    if cluster.len() > 1 {
        if let Some(ts) = cluster.timestamp_end(false) {
            properties.insert(
                String::from("timestamp_end"),
                to_value((ts.as_seconds_f64() * 1000.0) as i64).unwrap(),
            );
        }
    }

    // Absolute timestamp
    if let Some(dt) = cluster.datetime_start() {
        let name = if cluster.len() > 1 {
            "datetime_start"
        } else {
            "datetime"
        };
        properties.insert(
            String::from(name),
            to_value(dt.to_string()).unwrap(),
        );
    }
    if cluster.len() > 1 {
        if let Some(dt) = cluster.datetime_end(false) {
            properties.insert(
                String::from("datetime_end"),
                to_value(dt.to_string()).unwrap(),
            );
        }
    }

    properties
}

/// Generate GeoJSON Feature ID from numerical value.
fn geojson_id(id: usize) -> Id {
    Id::Number(Number::from(id))
}
