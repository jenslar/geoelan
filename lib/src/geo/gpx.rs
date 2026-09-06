//! Generate GPX objects.
//! GPX is only for logging location and can not express
//! complex geometries such as linestrings or polygons.
//! Complex geometries will instead be exported to single points.
//! See: <https://pitstopper.net/articles/gpx-anatomy-tracks-routes-waypoints.html>

use std::{fs::File, path::Path};

use gpx::{
    Gpx,
    GpxVersion,
    Track,
    Waypoint
};

use crate::{GeoElanError, geo::{GeoCluster, GeoMultiCluster, GeoShape}};

pub fn gpx_write(
    gpx: &Gpx,
    path: &Path,
    overwrite: bool,
) -> Result<(), GeoElanError> {
    let mut file = match overwrite {
        true => File::create(path)?,
        false => File::create_new(path)?,
    };
    Ok(gpx::write(gpx, &mut file)?)
}

/// Returns `Gpx`.
/// If shape is either marked `Point` or marked `Circle`,
/// a GPX with Waypoints is returned, rather than a GPX with a track
/// and segments containing Waypoints.
pub fn gpx_from_geoshape(
    geoshape: &GeoShape,
    name: Option<&str>,
    source_device: Option<&str>,
) -> Gpx {
    let mut g = Gpx::default();
    g.version = GpxVersion::Gpx11;

    // Add geo data, not using Route (yet?)
    match (geoshape.is_point(), geoshape.is_marked()) {
        // add Point and Circle as Waypoints in the gpx root
        (true, true) => g.waypoints = gpx_points_from_geoshape(geoshape),
        // and track covers the rest...
        _ => g.tracks = vec![gpx_track_from_geoshape(geoshape, name, source_device)],
    }

    let mut metadata = gpx::Metadata::default();
    metadata.name = name.map(String::from);
    metadata.description = source_device.map(String::from);

    g
}

/// Generates GPX track from geo shape.
pub fn gpx_track_from_geoshape(
    geoshape: &GeoShape,
    name: Option<&str>,
    source: Option<&str>,
) -> Track {
    match geoshape {
        GeoShape::Point{ cluster, ..} => gpx_track_from_cluster(
            cluster,
            name,
            source
        ),
        GeoShape::Circle{center_points, .. } => gpx_track_from_cluster(
            center_points,
            name,
            source
        ),
        GeoShape::LineString{ cluster, ..} => gpx_track_from_cluster(
            cluster,
            name,
            source
        ),
        GeoShape::MultiLineString{ multicluster, .. } => gpx_track_from_multicluster(
            multicluster,
            name,
            source
        ),
    }
}

/// Generates GPX track from geo shape.
pub fn gpx_routes_from_geoshape(
    geoshape: &GeoShape,
    name: Option<&str>,
    source: Option<&str>,
) -> Vec<gpx::Route> {
    match geoshape {
        GeoShape::Point{ cluster, ..} => vec![gpx_route_from_cluster(
            cluster,
            name,
            source
        )],
        GeoShape::Circle{center_points, .. } => vec![gpx_route_from_cluster(
            center_points,
            name,
            source
        )],
        GeoShape::LineString{ cluster, ..} => vec![gpx_route_from_cluster(
            cluster,
            name,
            source
        )],
        GeoShape::MultiLineString{ multicluster, .. } => gpx_routes_from_multicluster(
            multicluster,
            name,
            source
        ),
    }
}

/// Generates a GPX route.
/// Similar to track, but usually represents
/// points travelled VIA, e.g. POI's logged
/// on the way (use for geo type point marked single).
pub fn gpx_route_from_cluster(
    cluster: &GeoCluster,
    name: Option<&str>,
    source: Option<&str>, // GoPro model name etc
) -> gpx::Route {
    let mut route = gpx::Route::new();
    route.description = cluster.global_description().map(String::from);
    route.name = name.map(String::from);
    route.source = source.map(String::from);
    route.points = cluster.iter_points()
        .map(|p| Waypoint::from(p))
        .collect();
    route
}

/// Generates GPX routes from a multi cluster.
/// Similar to track, but usually represents
/// points travelled VIA, e.g. POI's logged
/// on the way (use for geo type point marked single).
pub fn gpx_routes_from_multicluster(
    multicluster: &GeoMultiCluster,
    name: Option<&str>,
    source: Option<&str>, // GoPro model name etc
) -> Vec<gpx::Route> {
    multicluster
        .iter_clusters()
        .map(|cluster| gpx_route_from_cluster(cluster, name, source))
        .collect()
}

/// Generates a GPX track with a single
/// track segment from a point cluster.
/// Usually the path travelled
/// (use for geo type point marked).
pub fn gpx_track_from_cluster(
    cluster: &GeoCluster,
    name: Option<&str>,
    source: Option<&str>, // GoPro model name etc
) -> gpx::Track {
    let mut track = gpx::Track::new();
    track.description = cluster.global_description().map(String::from);
    track.name = name.map(String::from);
    track.source = source.map(String::from);
    track.segments = vec![gpx_tracksegment_from_cluster(cluster)];
    track
}

/// Generates a GPX track with a multiple
/// track segments from a multi cluster.
/// Segments are not necessarily connected
/// (use for geo type point marked).
pub fn gpx_track_from_multicluster(
    multicluster: &GeoMultiCluster,
    name: Option<&str>,
    source: Option<&str>, // GoPro model name etc
) -> gpx::Track {
    let mut track = gpx::Track::new();
    track.description = multicluster.global_description().map(String::from);
    track.name = name.map(String::from);
    track.source = source.map(String::from);
    track.segments = multicluster.iter_clusters()
        .map(|cluster| gpx_tracksegment_from_cluster(cluster))
        .collect();
    track
}

/// Generates a GPX track segment
/// from a point cluster.
pub fn gpx_tracksegment_from_cluster(
    cluster: &GeoCluster,
) -> gpx::TrackSegment {
    let mut segment = gpx::TrackSegment::new();
    segment.points = gpx_points_from_cluster(cluster);
    segment
}

/// Generates a GPX waypoints
/// from geometry shape if it represents
/// either of the two "point" geometries,
/// `Point` or `Circle` (center points for `Circle`).
pub fn gpx_points_from_geoshape(
    geoshape: &GeoShape,
) -> Vec<Waypoint> {
    match geoshape {
        GeoShape::Point { cluster, .. } => gpx_points_from_cluster(cluster),
        GeoShape::Circle { center_points, .. } => gpx_points_from_cluster(center_points),
        _ => Vec::new(),
    }
}

/// Generates a GPX waypoints
/// from a point cluster.
/// As top-level element, part of track segment
/// or route.
pub fn gpx_points_from_cluster(
    cluster: &GeoCluster,
) -> Vec<Waypoint> {
    cluster.iter_points()
        .map(|p| Waypoint::from(p))
        .collect()
}
