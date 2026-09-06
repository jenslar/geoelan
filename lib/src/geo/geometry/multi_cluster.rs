use std::collections::HashSet;
use std::str::FromStr;

use eaf_rs::Tier;
use wkt::Wkt;

use crate::eaf::eaf_annotation_values_from_cluster;
use crate::{
    GeoElanError,
    geo::GeoPoint
};

use crate::geo::{
    GeoAttributes,
    GeoCluster,
};

#[derive(Debug, Default, Clone)]
pub struct GeoMultiCluster {
    /// Grouped Geo clusters.
    pub(crate) clusters: Vec<GeoCluster>,
    /// Attributes for the entire multi-cluster.
    pub(crate) attributes: GeoAttributes,
}

impl GeoMultiCluster {
    pub fn from_clusters(clusters: &[GeoCluster]) -> Self {
        let attributes = GeoAttributes::average_from_iter(
            clusters
                .iter()
                .map(|c| c.global_attributes())
        );
        Self {
            clusters: clusters.to_owned(),
            attributes,
        }
    }

    pub fn len_points(&self) -> usize {
        self.clusters
            .iter()
            .map(|cluster| cluster.len())
            .sum()
    }

    pub fn len_clusters(&self) -> usize {
        self.clusters.len()
    }

    pub fn first_cluster(&self) -> Option<&GeoCluster> {
        self.clusters.first()
    }

    pub fn last_cluster(&self) -> Option<&GeoCluster> {
        self.clusters.last()
    }

    pub fn first_point(&self) -> Option<&GeoPoint> {
        self.clusters
            .first()
            .and_then(|c| c.first())
    }

    pub fn last_point(&self) -> Option<&GeoPoint> {
        self.clusters
            .last()
            .and_then(|c| c.last())
    }

    /// Downsamples all underlying clusters individually.
    /// `min` is the minimum nuber of points left
    /// after downsampling.
    /// E.g. constructing a polyline requires a minimum of
    /// two points.
    pub fn downsample(
        self,
        downsample_factor: usize,
        min: Option<usize>,
    ) -> Self {
        Self {
            clusters: self.clusters.into_iter()
                .map(|geo| geo.downsample(downsample_factor, min))
                .collect(),
            ..self
        }
    }

    /// Mutably downsamples all underlying clusters individually.
    /// `min` is the minimum nuber of points left
    /// after downsampling.
    /// E.g. constructing a polyline requires a minimum of
    /// two points.
    pub fn downsample_mut(
        &mut self,
        downsample_factor: usize,
        min: Option<usize>
    ) {
        self.clusters.iter_mut()
            .for_each(|geo| geo.downsample_mut(downsample_factor, min));
    }

    /// Returns an iterator over all points in the underlying
    /// clusters.
    pub fn iter_points(&self) -> impl Iterator<Item = &GeoPoint> {
        self.clusters.iter()
            .flat_map(|geo| geo.iter_points())
    }

    /// Returns an iterator over all point clusters,
    /// yielding a points slice for each.
    pub fn iter_clusters(&self) -> impl Iterator<Item = &GeoCluster> {
        self.clusters.iter()
    }

    // pub fn global_attributes(&self) -> impl Iterator<Item = &GeoAttribute> {
    //     self.attributes.iter()
    // }
    pub fn global_attributes(&self) -> &GeoAttributes {
        &self.attributes
    }

    pub fn point_attributes(&self) -> impl Iterator<Item = &GeoAttributes> {
        self.iter_points()
            .map(|point| point.attributes())
    }

    // /// Returns all unique descriptions. Unordered.
    // pub(crate) fn unique_descriptions(&self) -> HashSet<String> {
    //     self.points()
    //         .filter_map(|point| point.description().map(String::from).to_owned())
    //         .collect()
    // }

    /// Iterate all unique descriptions.
    /// Note that these may be fewer in number than there
    /// are points.
    pub(crate) fn unique_descriptions(&self) -> impl Iterator<Item = &str> {
        let mut uniq_buf: HashSet<&str> = HashSet::new();
        self.iter_points()
            .filter_map(move |point| {
                let description = point.description()?;
                if uniq_buf.insert(description) {
                    Some(description)
                } else {
                    None
                }
            })
    }

    /// Description set at point multi-cluster level.
    pub fn global_description(&self) -> Option<&str> {
        self.attributes.description()
    }

    pub fn wkt_multilinestring_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let wkt = Wkt::from_str(&format!("MULTILINESTRING ZM ({})",
            self.wkt_inner(false)
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    pub fn wkt_multipolygon_zm(&self) -> Result<Wkt<f64>, GeoElanError> {
        let wkt = Wkt::from_str(&format!("MULTIPOLYGON ZM ({})",
            self.wkt_inner(true)
        )).map_err(|e| GeoElanError::WktFromStr(e))?;

        Ok(wkt)
    }

    /// Returns the "inner" (data) part of
    /// a WKT ZM representation as
    /// `"(LAT1-1 LON1-1 ALT1-1 TIME1-1, LAT1-2 LON1-2 ALT1-2 TIME1-2, ...), (LAT2-1 LON2-1 ALT2-1 TIME2-1, ...)"`.
    /// For e.g. generating linestrings, and polygons.
    pub fn wkt_inner(
        &self,
        multi_polygon: bool,
    ) -> String {
        self.clusters.iter()
            .map(|c| if multi_polygon {
                format!("(({}))", c.wkt_inner())
            } else {
                format!("({})", c.wkt_inner())
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Converts current geometry shape to flat geo cluster.
    /// Polygons return `None` as they are closer to a single
    /// point and are not chronological point sequencies.
    pub fn as_geocluster(&self) -> GeoCluster {
        GeoCluster {
            points: self.iter_points().cloned().collect(),
            attributes: self.global_attributes().to_owned(),
        }
    }

    /// Converts current geometry shape to ELAN annotation values
    /// (`Vec<(String, i64, i64)>`).
    pub fn to_eaf_annotation_values(&self) -> Result<Vec<(String, i64, i64)>, GeoElanError> {
        eaf_annotation_values_from_cluster(&self.as_geocluster())
    }

    /// Generates an ELAN tier from underlying point values.
    /// Returns error if no annotations can be generated (e.g. no points).
    pub fn to_eaf_tier(&self, tier_id: &str) -> Result<Tier, GeoElanError> {
        let annotation_values = self.to_eaf_annotation_values()?;
        Ok(Tier::main_from_values(&annotation_values, tier_id, None)?)
    }
}
