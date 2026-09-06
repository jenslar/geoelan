//! Geo-related functions, including generating KML + GeoJSON.

use log::warn;

use crate::geo::{
    GeoAttributes,
    GeoPoint,
};

pub fn average(nums: &[f64]) -> f64 {
    nums.iter().sum::<f64>() / nums.len() as f64
}

/// Downsample points.
/// Clusters points in sizes equal to `sample_factor`,
/// then downsamples each sub-cluster to a single point.
/// Optionally set a minimum number of points to return via `min`.
/// If `sample_factor` results in fewer points than `min`,
/// `min` will be used in its place.
pub fn downsample_points(
    points: &[GeoPoint],
    mut sample_factor: usize,
    min: Option<usize>,
) -> Vec<GeoPoint> {
    // points may be empty due to being filtered out
    // (satellite lock level too low, or DOP too high for GoPro)
    if points.is_empty() {
        return Vec::new();
    }

    match sample_factor {
        // avoid division by 0
        0 => {
            warn!("Sample factor cannot be 0. Skipping downsample.");
            return points.to_vec()
        },
        1 => return points.to_vec(),
        // ensure downsampling will at lest yield a single point
        f if f > points.len() => sample_factor = points.len(),
        _ => (),
    }

    // Int division for checking if downsample factor
    // causes fewer than optionally set min number of points
    if let Some(m) = min {
        if (points.len() / sample_factor) < m {
            // div_ceil will be in upcoming rust version:
            // https://github.com/rust-lang/rfcs/issues/2844
            // sample_factor = points.len().div_ceil(m);
            // sample_factor = (points.len() as f64 / m as f64).ceil() as usize // should this be .floor()?
            // 220914 changed to .floor()
            sample_factor = (points.len() as f64 / m as f64).floor() as usize // .floor() IS UNTESTED
        }
    }

    points.chunks(sample_factor)
        .map(|c| average_points(c))
        .collect::<Vec<_>>()
}

/// Returns latitude dependent average for specified coordinate cluster.
///
/// > Note: Prune on dilution of precision (GoPro)
/// > and satellite lock level (GoPro), *before* averaging.
pub fn average_points(points: &[GeoPoint]) -> GeoPoint {
    // see: https://carto.com/blog/center-of-points/
    // atan2(y,x) where y = sum((sin(yi)+...+sin(yn))/n), x = sum((cos(xi)+...cos(xn))/n), y, i in radians

    let deg2rad = std::f64::consts::PI / 180.0; // inverse for radians to degress

    let mut lon_rad_sin: Vec<f64> = Vec::new(); // sin values
    let mut lon_rad_cos: Vec<f64> = Vec::new(); // cos values
    let mut lat_rad: Vec<f64> = Vec::new(); // arithmetic average ok
    // let mut alt: Vec<f64> = Vec::new(); // arithmetic average ok
    // let mut sp2d: Vec<f64> = Vec::new(); // arithmetic average ok
    // let mut sp3d: Vec<f64> = Vec::new(); // arithmetic average ok
    // let mut time_as_ms: Vec<i64> = Vec::new();

    for pt in points.iter() {
        lon_rad_sin.push((pt.longitude() * deg2rad).sin()); // get the sin values immediately
        lon_rad_cos.push((pt.longitude() * deg2rad).cos()); // get the cos values immediately
        lat_rad.push(pt.latitude() * deg2rad); // arithmetic avg ok, only converts to radians
        // alt.push(pt.altitude());
        // sp2d.push(pt.speed2d().unwrap_or_default());
        // sp3d.push(pt.speed3d().unwrap_or_default());
        // time_as_ms.push(
        //     pt.timestamp()
        //         .map(|t| (t.as_seconds_f64() * 1000.0) as i64)
        //         .unwrap_or(0),
        // );
    }

    // AVERAGING LATITUDE DEPENDANT LONGITUDES
    let lon_rad_sin_sum = average(&lon_rad_sin);
    let lon_rad_cos_sum = average(&lon_rad_cos);
    let lon_avg_deg = f64::atan2(lon_rad_sin_sum, lon_rad_cos_sum) / deg2rad; // -> degrees
    let lat_avg_deg = average(&lat_rad) / deg2rad; // -> degrees
    // let alt_avg = average(&alt);

    // timestamp for unerlying
    // let ts_sys_first = points.first().map(|p| p.systemtime().to_owned()).unwrap_or(GeoPoint::systemtime_default());
    GeoPoint::new(
        lat_avg_deg,
        lon_avg_deg,
        &GeoAttributes::average_from_points(points),
    )
}

/// Returns `true` if the first point in a cluster
/// has a description and `false` otherwise.
/// Returns `false` if the cluster is empty.
fn is_marked(point_cluster: &[GeoPoint]) -> bool {
    point_cluster
        .first()
        .map(|p| p.description().is_some())
        .unwrap_or(false)
}

/// Returns sequential mid-point of cluster,
/// or the average of the two mid-points
/// if an even number of points.
pub fn midpoint(points: &[GeoPoint]) -> GeoPoint {
    match points.len() % 2 {
        // even number of points,
        // find the two mid-points,
        // caclulate the avergare
        0 => {
            let (idx1, idx2) = (points.len() / 2, points.len() / 2 - 1);
            average_points(&[points[idx1].to_owned(), points[idx2].to_owned()])
        },
        // uneven number of points,
        // use the actual mid-point
        _ => points[points.len() / 2].to_owned() // int division by 2 returns 0-based index mid-point
    }
}

/// Calculate the great circle distance in kilometers between two points
/// on earth's surface (specified in decimal degrees)
pub fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let deg2rad = std::f64::consts::PI / 180.0; // inverse for radians to degress

    // convert decimal degrees to radians
    let (lon1, lat1, lon2, lat2) = (
        lon1 * deg2rad,
        lat1 * deg2rad,
        lon2 * deg2rad,
        lat2 * deg2rad,
    );

    // haversine formula
    let dlon = lon2 - lon1;
    let dlat = lat2 - lat1;

    // let a = sin((dlat)/2)^2 + cos(lat1) * cos(lat2) * sin(dlon/2)^2;
    let a = (dlat / 2.).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.).sin().powi(2);
    let c = 2. * a.sqrt().asin();
    let r = 6371.; // Radius of earth in kilometers. Use 3956 for miles

    c * r
}
