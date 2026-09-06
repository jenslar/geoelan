//! Compile geo-data as gepackage.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use log::info;
use rusqlite_gpkg::{ColumnSpec, ColumnType, Gpkg, params};


use crate::geo::GeoShape;
use crate::GeoElanError;

const INVALID_CHARS: [char; 10] = ['-', ':', '.', '/', '&', '<', '>', '"', '\'', '*'];
const INVALID_STRINGS: [&'static str; 3] = ["select", "table", "count"];

/// Crude layer name sanitation.
/// Replaces any "forbidden" character (any of `-, :, ., /, &, <, >, ", ', *`)
/// with underscore `_`.
/// TODO: Should also remove/replace SQL keywords: select, table, or count
pub fn gpkg_sanitize_layer_name(layer_name: &str) -> String {
    layer_name
        .chars()
        .map(|c| if INVALID_CHARS.contains(&c) {
            '_'
        } else {
            c
        })
        .collect()
}

pub fn geopackage_write(
    geopackage: &Gpkg,
    path: &Path,
) -> Result<(), GeoElanError> {
    let mut file = File::create_new(path)?;
    Ok(file.write_all(&geopackage.to_bytes()?)?)
}

pub fn geopackage_from_geoshape(
    geoshape: &GeoShape,
    layer_name: &str,
) -> Result<Gpkg, GeoElanError> {
    let gpkg = Gpkg::open_in_memory()?;
    let columns = vec![
        ColumnSpec {
            name: "description".to_string(),
            column_type: ColumnType::Varchar
        },
    ];
    let name = gpkg_sanitize_layer_name(layer_name);
    let layer = gpkg.create_layer(
        &name,
        "geom",
        geoshape.to_wkb_geometry_type(),
        wkb::reader::Dimension::Xyzm,
        4326,
        &columns
    )?;

    for (feature, parameters) in geopackage_features_from_geoshape(geoshape)? {
        layer.insert(feature, &parameters)?;
    }

    Ok(gpkg)
}

pub fn geopackage_update_from_geoshape(
    geoshape: &GeoShape,
    geopackage: &Gpkg,
    layer_name: &str, // existing or new layer
) -> Result<(), GeoElanError> {
    let name = gpkg_sanitize_layer_name(layer_name);
    let layer = geopackage
        .get_layer(&name)
        .or(
            geopackage.create_layer(
                &name,
                "geom",
                geoshape.to_wkb_geometry_type(),
                wkb::reader::Dimension::Xyzm,
                4326,
                &[]
            )
        )?;

    for (feature, parameters) in geopackage_features_from_geoshape(geoshape)? {
        layer.insert(feature, &parameters)?;
    }

    info!("[GPKG] Added {} points to layer '{}'",
        layer.features()?.iter().count(),
        &name
    );

    Ok(())
}

pub fn geopackage_features_from_geoshape(
    geoshape: &GeoShape,
) -> Result<Vec<(wkt::Wkt, [rusqlite_gpkg::Value; 1])>, GeoElanError> {
    match geoshape {
        GeoShape::Point { cluster, .. } => cluster
            .iter_points()
            .map(|point| Ok((
                point.wkt_point_zm()?,
                params!(
                    point.description()
                        .unwrap_or_default()
                ).to_owned()
            )))
            .collect(),
        GeoShape::Circle { multicluster, .. } => multicluster
            .iter_clusters()
            .map(|cluster| Ok((
                cluster.wkt_polygon_zm()?,
                params!(
                    cluster.global_description()
                        .unwrap_or_default()
                ).to_owned()
            )))
            .collect(),
        GeoShape::LineString { cluster, .. } => Ok(vec![(
            cluster.wkt_linestring_zm()?,
            params!(
                cluster.global_description()
                    .unwrap_or_default()
            ).to_owned()
        )]),
        GeoShape::MultiLineString { multicluster, .. } => multicluster
            .iter_clusters()
            .map(|cluster| Ok((
                cluster.wkt_linestring_zm()?,
                params!(
                    cluster.global_description()
                        .unwrap_or_default()
                ).to_owned()
            )))
            .collect(),
    }
}
