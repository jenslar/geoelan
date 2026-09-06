//! Annotate GPS-log with ELAN annotations.
//! Export the result to GeoJSON, KML, GPX.
//! Note that functionality in terms of geo features
//! differ between formats.

use eaf_rs::Tier;
use geojson::GeoJson;
use gpx::Gpx;
use kml::KmlDocument;
use log::info;
use rusqlite_gpkg::Gpkg;

use crate::{GeoElanError, Source, geo::{GeoCluster, GeoType}};

/// Returns GeoJSON, KML, GPX, and GeoPackage objects.
/// Extracts geo data from `Source`.
pub fn eaf2geo_from_source(
    source: &mut Source,
    eaf_feature_tier: &Tier,
    min_satellite_lock_level: Option<u32>,
    max_dilution_of_precision: Option<f64>,
    downsample_factor: Option<usize>,
    geotype: &GeoType,
    kml_cdata: bool, // kml_only
) -> Result<(KmlDocument, GeoJson, Gpx, Gpkg), GeoElanError> {
    if eaf_feature_tier.is_empty() {
        return Err(GeoElanError::EmptyTier(eaf_feature_tier.tier_id.to_owned()));
    }

    let geoshape = source.geoshape(
        Some(eaf_feature_tier),
        Some(geotype),
        min_satellite_lock_level,
        max_dilution_of_precision,
        downsample_factor
    )?;

    let name = source.basename();

    let kml = geoshape.kml(name.as_deref(), kml_cdata);
    let json = geoshape.geojson(false);
    let gpkg = geoshape.geopackage(name.as_deref().unwrap_or(eaf_feature_tier.tier_id.as_str()))?;
    let gpx = geoshape.gpx(name.as_deref(), Some(source.device().as_str()));

    info!("[GEO] Generated Geopackage, GeoJSON, KML, and GPX");

    Ok((kml, json, gpx, gpkg))
}

/// Returns GeoJSON, KML, GPX, and GeoPackage objects.
/// Extracts geo data from EAF tier with geo coordinates.
pub fn eaf2geo_from_eaf(
    eaf_tier_geo: &Tier,
    eaf_tier_feature: &Tier,
    downsample_factor: Option<usize>,
    geotype: &GeoType,
    kml_cdata: bool,
) -> Result<(KmlDocument, GeoJson, Gpx, Gpkg), GeoElanError> {
    if eaf_tier_feature.is_empty() {
        return Err(GeoElanError::EmptyTier(eaf_tier_feature.linguistic_type_ref.to_owned()));
    }
    if eaf_tier_geo.is_empty() {
        return Err(GeoElanError::EmptyTier(eaf_tier_geo.tier_id.to_owned()));
    }

    let cluster = GeoCluster::from_eaf_tier(eaf_tier_geo, None);
    let geoshape = cluster.to_geoshape(
        Some(eaf_tier_feature),
        geotype,
        downsample_factor
    );

    let kml = geoshape.kml(Some(&eaf_tier_feature.tier_id), kml_cdata);
    let json = geoshape.geojson(false);
    let gpkg = geoshape.geopackage(&eaf_tier_feature.tier_id)?;
    let gpx = geoshape.gpx(Some(&eaf_tier_feature.tier_id), Some(&eaf_tier_geo.tier_id));

    info!("[GEO] Generated Geopackage, GeoJSON, KML, and GPX");

    Ok((kml, json, gpx, gpkg))
}

// pub fn tier2geo(
//     geo: &mut GeoCluster,
//     feature_tier: &Tier,
//     geotype: &GeoType,
//     kml_cdata: bool, // kml_only
// ) -> Result<(KmlDocument, GeoJson), GeoElanError> {
//     let cluster = geo2multicluster(geo, &feature_tier, None);

//     // 4. Generate KML and GeoJSON
//     let kml = cluster.kml(false, kml_cdata, Some(geotype));
//     let json = cluster.geojson(geotype);
//     // TODO gpx, gpkg
//     info!("Generated KML and GeoJSON");

//     Ok((kml, json))
// }

// /// Generates `GeoCluster` by grouping
// /// `Geo` points consecutively on whether
// /// they have a descrption or not (stemming
// /// from an EAF annotation value).
// pub fn geo2multicluster(
//     // geo: &mut Geo,
//     cluster: &mut GeoCluster,
//     feature_tier: &Tier,
//     downsample_factor: Option<usize>,
// ) -> GeoMultiCluster {
//     info!("Processing points...");
//     // usually points.len >> annotations.len
//     // so opt for iterating points once, annotations multiple times?
//     // logic ok?
//     // i.e. iter points then find first annotation
//     // with a timespan that intersects with point's "lifetime"
//     // (the points log time + time until next point logged)
//     cluster.par_iter_points_mut()
//         .for_each(|point| {
//             feature_tier.annotations
//                 .iter()
//                 .find(|annotation| {
//                     // Possible design issue in locations where GPS has
//                     // no or little line of sight.
//                     //
//                     // Currently checking whether the annoation timespan
//                     // intersects with the points "lifetime" as in
//                     // duration until the next point is logged.
//                     // The risk is that if the GPS does not log
//                     // anything for a very long time, the last position
//                     // will have a very long "lifetime" and mapped
//                     // to events that in reality occurred some distance
//                     // away from the last "good" point.
//                     if let (Some(start), Some(end)) = annotation.timeslot_value() {
//                         point.timespan_intersects(
//                             start.milliseconds(),
//                             end.milliseconds()
//                         )
//                     } else {
//                         false
//                     }
//                 })
//                 .map(|annotation| point.add_desciption(annotation.value().as_str()));
//         });

//     // 3. create multi-clusters of annotated/unannotated points, downsample if set
//     let mut multicluster = cluster.group_by_description();
//     if let Some(downsample) = downsample_factor {
//         let len_before = multicluster.len_points();
//         multicluster.downsample_mut(downsample, None); // change to apply_geoshape here
//         let len_after = multicluster.len_points();
//         info!("Downsampled from {len_before} to {len_after} points");
//     }

//     multicluster
// }
