//! GUI geo-related functions, including generating KML + GeoJSON.

use std::{collections::BTreeMap, path::Path};

use egui::{Context, DragPanButtons};
use geoelan_lib::{Source, Tier, geo::{GeoCluster, GeoPoint, GeoShape, GeoType, SatelliteLockLevel}, geo_types, geojson::GeoJson};
use walkers::{HttpOptions, HttpTiles, MapMemory, Plugin, PmTiles, Style, Tile, Tiles, sources::OpenFreeMap};
use walkers_extras::{GeoJsonLayer, LabeledSymbol, Places};

// // #[derive(Default)]
// pub enum TileProvider {
//     // #[default]
//     OpenFreeMap(HttpTiles),
//     PmTiles(walkers::PmTiles),

// }
// #[derive(Default)]
pub enum TileProvider {
    OpenFreeMap(HttpTiles),
    PmTiles(PmTiles),
}

impl AsRef<dyn Tiles> for TileProvider {
    fn as_ref(&self) -> &(dyn Tiles + 'static) {
        match self {
            Self::OpenFreeMap(tiles) => tiles,
            Self::PmTiles(tiles) => tiles,
        }
    }
}

pub struct GeoTypes {
    pub available: BTreeMap<String, GeoType>,
    // pub active: String,
    // pub selected: String,
    pub active: GeoType,
    pub selected: GeoType,
}

impl GeoTypes {
    pub fn new() -> Self {
        Self {
            available: GeoType::as_map_no_circle(),
            // active: GeoType::Point.to_string(),
            // selected: GeoType::Point.to_string(),
            active: GeoType::Point,
            selected: GeoType::Point,
        }
    }

    // pub fn get(&mut self, selected: &str) -> Option<&GeoType> {
    pub fn get(&mut self, selected: &str) -> Option<&GeoType> {
        // self.selected = selected.to_string();
        self.selected = GeoType::from(selected);
        self.available.get(selected)
    }
}

pub struct GeoElanMap {
    /// Raw point cluster.
    /// Should NOT be downsampled.
    /// GeoShape exists for that purpose.
    pub geocluster: GeoCluster,
    /// The final shape projected on the map.
    pub geoshape: GeoShape,
    pub center: GeoPoint,
    pub dilution_of_precision_min: Option<f64>,
    pub dilution_of_precision_max: Option<f64>,
    pub satellite_lock_level_min: Option<SatelliteLockLevel>,
    pub satellite_lock_level_max: Option<SatelliteLockLevel>,
    pub distance_km: f64,
    pub displacement_km: f64,
    pub first_point: Option<GeoPoint>,
    pub last_point: Option<GeoPoint>,
    pub map_memory: MapMemory,
    // tiles: TileProvider,
    pub geotypes: GeoTypes,
    pub tiles: HttpTiles,
    /// Whether to reload points on map
    /// or not.
    pub reload_mapdata: bool,
    // /// Set to true if satellite lock level or
    // /// dilution of precision changed.
    // pub reload_mapdata_tier: bool,
    // /// Set to true if satellite lock level or
    // /// dilution of precision changed.
    // pub reload_mapdata_gopro: bool,
    pub places: Vec<LabeledSymbol>,
    pub geojson: Option<GeoJson>,
}

// impl Default for GeoElanMap {
//     fn default() -> Self {
//         let point = GeoPoint::from(geo_types::Point::new(0., 0.));
//         let cluster = GeoCluster::from_points(&[point.clone()]);
//         let geoshape = GeoShape::from_cluster(&cluster, None, None);
//         Self {
//             geoshape,
//             center: point,
//             map_memory: Default::default(),
//             // tiles: TileProvider::OpenFreeMap,
//             tiles: None,
//         }
//     }
// }

impl GeoElanMap {
    // pub fn new(
    //     ctx: Context,
    //     geoshape: &GeoShape,
    // ) -> GeoElanMap {
    //     Self {
    //         geoshape: geoshape.to_owned(),
    //         map_memory: MapMemory::default(),
    //         center: geoshape.center(),
    //         // tiles: openfreemap(ctx), // does not load, evn with mvt feature enabled
    //         tiles: openstreetmap(ctx),
    //         add_map_data: false,
    //         places: Vec::new(),
    //         geojson: None,
    //         // tiles: TileProvider::OpenFreeMap(openfreemap(ctx)),
    //         // tiles: Some(&mut tiles),
    //     }
    // }

    pub fn new(
        ctx: Context,
        geocluster: &GeoCluster,
        geotype: Option<&GeoType>,
        eaf_tier: Option<&Tier>,
        downsample_factor: Option<usize>,
    ) -> GeoElanMap {
        let geotype = geotype
            .cloned()
            .unwrap_or_default();
        let mut geotypes = GeoTypes::new();
        geotypes.selected = geotype.to_owned();
        let center = geocluster.center();
        // currently iterates the cluster one time for each extreme value...
        // let dilution_of_precision_min = geocluster.dilution_of_precision_min();
        // let dilution_of_precision_max = geocluster.dilution_of_precision_max();
        // let satellite_lock_level_min = geocluster.satellite_lock_level_min();
        // let satellite_lock_level_max = geocluster.satellite_lock_level_max();
        let geoshape = geocluster
            .to_owned()
            .to_geoshape(eaf_tier, &geotype, downsample_factor);
        let distance = geoshape.distance();
        let displacement = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        Self {
            geocluster: geocluster.to_owned(),
            geoshape,
            center,
            dilution_of_precision_min: geocluster.dilution_of_precision_min(),
            dilution_of_precision_max: geocluster.dilution_of_precision_max(),
            satellite_lock_level_min: geocluster.satellite_lock_level_min(),
            satellite_lock_level_max: geocluster.satellite_lock_level_max(),
            distance_km: distance,
            displacement_km: displacement,
            first_point: first_point,
            last_point: last_point,
            map_memory: MapMemory::default(),
            geotypes,
            // tiles: openfreemap(ctx), // does not load, evn with mvt feature enabled
            tiles: openstreetmap(ctx),
            reload_mapdata: true,
            places: Vec::new(),
            geojson: None,
            // tiles: TileProvider::OpenFreeMap(openfreemap(ctx)),
            // tiles: Some(&mut tiles),
        }
    }

    pub fn with_lock_dop(
        self,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        eaf_tier: Option<&Tier>,
        downsample_factor: Option<usize>,
    ) -> Self {
        let geoshape = self.geocluster
            .to_owned()
            .prune(min_satellite_lock_level, max_dilution_of_precision)
            .to_geoshape(eaf_tier, self.geotype(), downsample_factor);
        let distance_km = geoshape.distance();
        let displacement_km = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        Self {
            geoshape,
            distance_km,
            displacement_km,
            first_point,
            last_point,
            ..self
        }
    }

    pub fn with_lock_dop_mut(
        &mut self,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        eaf_tier: Option<&Tier>,
        downsample_factor: Option<usize>,
    ) {
        let geoshape = self.geocluster
            .to_owned()
            .prune(min_satellite_lock_level, max_dilution_of_precision)
            .to_geoshape(eaf_tier, self.geotype(), downsample_factor);
        let distance_km = geoshape.distance();
        let displacement_km = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        self.geoshape = geoshape;
        self.distance_km = distance_km;
        self.displacement_km = displacement_km;
        self.first_point = first_point;
        self.last_point = last_point;
        self.reload_mapdata = true;
    }

    pub fn reset(
        &mut self,
        preserve_geotype: bool,
        tier: Option<&Tier>,
    ) {
        let geotype = match preserve_geotype {
            true => self.geotype(),
            false => &GeoType::Point,
        };
        self.geoshape = self.geocluster
            .to_owned()
            .to_geoshape(tier, geotype, None);
        self.center = self.geocluster.center();
        self.distance_km = 0.0;
        self.displacement_km = 0.0;
        self.first_point = self.geoshape.first_point().cloned();
        self.last_point = self.geoshape.last_point().cloned();
        if !preserve_geotype {
            self.geotypes.selected = GeoType::Point;
            self.geotypes.active = GeoType::Point;
        }
        self.reload_mapdata = true;
    }
    // pub fn reset_old(
    //     &mut self,
    // ) {
    //     // self.geoshape = self.geocluster.to_owned().to_geoshape(None, &GeoType::default(), None);
    //     self.geoshape = self.geocluster.to_owned().to_geoshape(None, &GeoType::Point, None);
    //     self.center = self.geocluster.center();
    //     self.distance_km = 0.0;
    //     self.displacement_km = 0.0;
    //     self.first_point = self.geoshape.first_point().cloned();
    //     self.last_point = self.geoshape.last_point().cloned();
    //     self.geotypes.selected = GeoType::Point;
    //     self.geotypes.active = GeoType::Point;
    //     self.reload_mapdata = true;
    // }

    pub fn with_geotype(
        self,
        geotype: &GeoType,
        downsample_factor: Option<usize>,
    ) -> GeoElanMap {
        let geoshape = self.geocluster
            .to_owned()
            .to_geoshape(None, geotype, downsample_factor);
        let distance_km = geoshape.distance();
        let displacement_km = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        Self {
            geoshape,
            distance_km,
            displacement_km,
            first_point,
            last_point,
            ..self
        }
    }

    pub fn with_geotype_mut(
        &mut self,
        geotype: &GeoType,
        downsample_factor: Option<usize>,
    ) {
        let geoshape = self.geocluster
                .to_owned()
                .to_geoshape(None, geotype, downsample_factor);
        self.geoshape = geoshape;
        self.distance_km = self.geoshape.distance();
        self.displacement_km = self.geoshape.displacement();
        self.first_point = self.geoshape.first_point().cloned();
        self.last_point = self.geoshape.last_point().cloned();
    }

    pub fn with_tier(
        self,
        eaf_tier: &Tier,
        downsample_factor: Option<usize>,
    ) -> GeoElanMap {
        let geoshape = self.geocluster
                .to_owned()
                .to_geoshape(Some(eaf_tier), self.geotype(), downsample_factor);
        let distance_km = geoshape.distance();
        let displacement_km = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        Self {
            geoshape: self.geocluster
                .to_owned()
                .to_geoshape(Some(eaf_tier), self.geotype(), downsample_factor),
            distance_km,
            displacement_km,
            first_point,
            last_point,
            ..self
        }
    }

    pub fn with_tier_mut(
        &mut self,
        eaf_tier: &Tier,
        geotype: Option<&GeoType>,
        downsample_factor: Option<usize>,
    ) {
        let geotype = geotype.unwrap_or(&GeoType::Point);
        self.geoshape = self.geocluster
            .to_owned()
            .to_geoshape(Some(eaf_tier), geotype, downsample_factor);
        self.distance_km = self.geoshape.distance();
        self.displacement_km = self.geoshape.displacement();
        self.first_point = self.geoshape.first_point().cloned();
        self.last_point = self.geoshape.last_point().cloned();
    }

    // pub fn reshape(
    //     &mut self,
    //     geotype: Option<&GeoType>,
    //     eaf_tier: Option<&Tier>,
    //     downsample_factor: Option<usize>,
    // ) {
    //     let geotype = geotype.unwrap_or(&GeoType::Point);
    //     self.geoshape = self.geocluster
    //         .to_owned()
    //         .to_geoshape(eaf_tier, &geotype, downsample_factor);
    // }

    pub fn prune(
        self,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        downsample_factor: Option<usize>,
    ) -> GeoElanMap {
        let geoshape = self.geocluster
                .to_owned()
                .prune(min_satellite_lock_level, max_dilution_of_precision)
                .to_geoshape(None, self.geotype(), downsample_factor);
        let distance_km = geoshape.distance();
        let displacement_km = geoshape.displacement();
        let first_point = geoshape.first_point().cloned();
        let last_point = geoshape.last_point().cloned();
        Self {
            geoshape,
            distance_km,
            displacement_km,
            first_point,
            last_point,
            ..self
        }
    }

    pub fn prune_mut(
        &mut self,
        min_satellite_lock_level: Option<u32>,
        max_dilution_of_precision: Option<f64>,
        downsample_factor: Option<usize>,
    ) {
        self.geoshape = self.geocluster
            .to_owned()
            .prune(min_satellite_lock_level, max_dilution_of_precision)
            .to_geoshape(None, self.geotype(), downsample_factor);
        self.distance_km = self.geoshape.distance();
        self.displacement_km = self.geoshape.displacement();
        self.first_point = self.geoshape.first_point().cloned();
        self.last_point = self.geoshape.last_point().cloned();
    }

    /// Returns number of points in GeoShape.
    pub fn len_points(&self) -> usize {
        self.geoshape.len_points()
    }

    /// Returns number of cluster in GeoShape,
    /// i.e. number of fetures, such as number of lines etc.
    pub fn len_clusters(&self) -> usize {
        self.geoshape.len_clusters()
    }

    pub fn len_features(&self) -> usize {
        self.geoshape.len_features()
    }

    /// Returns GeoTYpe.
    pub fn geotype(&self) -> &GeoType  {
        &self.geotypes.selected
    }

    // pub fn map(&mut self, ctx: Context) -> walkers::Map<'_, '_, '_> {
    pub fn map(&mut self) -> walkers::Map<'_, '_, '_> {
        walkers::Map::new(
            Some(&mut self.tiles),
            &mut self.map_memory,
            self.center.point().to_owned()
        )
        .with_plugin(Places::new(self.places.to_owned()))
    }

    pub fn geojson(&mut self) {
        // self.geojsonlayer = Some(GeoJsonLayer::new(
        //     self.geoshape.geojson(false),
        //     Style::default()
        // ));
        self.geojson = Some(self.geoshape.geojson(false));
    }

    pub fn geojson_layer(&self) -> Option<GeoJsonLayer> {
        match self.geojson.as_ref() {
            Some(g) => Some(GeoJsonLayer::new(
                g.to_owned(),
                Style::default()
            )),
            None => None,
        }
        // self.geojsonlayer = Some(GeoJsonLayer::new(
        //     self.geoshape.geojson(false),
        //     Style::default()
        // ));
    }

    pub fn places(&mut self) {
        self.places = self.geoshape
            .as_geocluster()
            .iter_points()
            .map(|p| place(p))
            .collect();
    }

    pub fn plugin(&self) -> impl Plugin {
        Places::new(self.places.to_owned())
    }

    pub fn openfreemap(ctx: Context) -> HttpTiles {
        openfreemap(ctx)
    }

    pub fn openstreetmap(ctx: Context) -> HttpTiles {
        openstreetmap(ctx)
    }
}

pub fn place(point: &GeoPoint) -> LabeledSymbol {
    use walkers::Position;
    use walkers_extras::{LabeledSymbolStyle, Symbol};

    LabeledSymbol {
        // position: Position::new(point.latitude, point.longitude),
        position: Position::new(point.longitude(), point.latitude()),
        // label: format!("{}.\nT: {}\nDOP: {}\nFIX: {}", idx+1, point.datetime, point.dop, point.fix),
        label: "".to_string(),
        // symbol: 0x25cf as char, // '●': Unicode U+25CF (category So: Symbol, other)
        // symbol: '\u{25CF}', // '●': Unicode U+25CF (category So: Symbol, other)
        // symbol: '\u{1F537}',
        // symbol: None,
        symbol: Some(Symbol::Circle("\u{2609}".into())),
        style: LabeledSymbolStyle {
            label_background: egui::Color32::TRANSPARENT, // could be set to color if annotated and transp if not
            symbol_stroke: egui::Stroke::new(1., egui::Color32::BLACK.gamma_multiply(0.8)),
            ..LabeledSymbolStyle::default()
        },
    }
}

pub fn places(geoshape: &GeoShape) -> impl walkers::Plugin {
    use walkers_extras::Places;

    Places::new(
        // geoshape.as_geocluster().iter_points().enumerate()
        //     .map(|(i, p)| place(p, i))
        geoshape
            .as_geocluster()
            .iter_points()
            .map(|p| place(p))
            .collect()
    )
}

/// Snatched from walkers demo.
fn http_options() -> HttpOptions {
    HttpOptions {
        // Not sure where to put cache on Android, so it will be disabled for now.
        cache: if cfg!(target_os = "android") || std::env::var("NO_HTTP_CACHE").is_ok() {
            None
        } else {
            Some(".cache".into())
        },
        ..Default::default()
    }
}

/// Returns OpenFreeMap tiles. Free for even commercial use.
/// Use as default.
fn openfreemap(ctx: Context) -> HttpTiles {
    HttpTiles::new(walkers::sources::OpenFreeMap, ctx) // does no work?
    // HttpTiles::with_options_and_style(
    //     walkers::sources::OpenFreeMap,
    //     http_options(),
    //     Style::openfreemap_bright(),
    //     ctx.to_owned(),
    // )
}

/// Returns OpenStreetMap tiles.
fn openstreetmap(ctx: Context) -> HttpTiles {
    HttpTiles::new(walkers::sources::OpenStreetMap, ctx)
    // HttpTiles::with_options(
    //     walkers::sources::OpenStreetMap,
    //     http_options(),
    //     ctx.to_owned(),
    // )
}

/// Returns local PMTiles tiles, from path (.pmtiles).
fn pmtiles(pmtiles_path: &Path, ctx: Context) -> PmTiles {
    PmTiles::with_style(
        pmtiles_path,
        Style::protomaps_light(),
        ctx.to_owned(),
    )
}
