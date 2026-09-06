use std::path::{Path, PathBuf};

use geoelan_lib::{DataType, Eaf, GeoElanError, GeoElanPlot, Gpkg, Scope, Source, Tier, affix_file_name, cam2eaf_single, geo::{GeoCluster, GeoPoint, GeoShape, GeoType, SatelliteLockLevel}, geo_types, geojson::GeoJson};

use crate::gui::{Export, ExportStatus, GeoElanMap, GeoElanSummary};

pub struct GeoElanState {
    pub view: GeoElanView,
    pub view_info: GeoElanViewInfo,
    pub view_geo: GeoElanViewGeo,
    pub cache: GeoElanCache,
    pub source: Source,
    pub source_file: Option<PathBuf>,
    pub source_file_active: Option<PathBuf>,
    pub source_dir: Option<PathBuf>,
    pub source_dir_active: Option<PathBuf>,
    pub source_locate_files: bool,

    /// ELAN-file
    pub eaf_file: Option<Eaf>,
    /// ELAN feature tier (used a as temporal filter on Geo data)
    pub eaf_tier: Option<Tier>,
    /// Filtered ELAN feature tier.
    /// Used to highlight what each annotation corresponds to in the geo-data.
    pub eaf_tier_filtered: Option<Tier>,
    /// Index of single, selected annotation.
    pub eaf_tier_filtered_index_selected: Option<usize>,
    pub eaf_tier_filtered_index_active: Option<usize>,
    pub eaf_tier_names: Vec<(String, usize)>,

    /// GeoPackage (for adding data to existing file)
    pub geopackage: Option<Gpkg>,
    pub geopackage_path: Option<PathBuf>,
    /// GeoPackage layer to write to.
    pub geopackage_layer: Option<String>,
    /// List of GeoPackage layers.
    pub geopackage_layers: Vec<String>,

    // INPUT PATHS
    // currently set via rfd file dialog,
    // but dropped file should set these as
    // well, then if not empty act accordingly,
    // load data, create Source etc
    /// Path to video clip.
    // pub(crate) path_video_current: Option<PathBuf>, // path checked for loading
    // pub(crate) path_video_selected: Option<PathBuf>, // temp path, not checked for loading
    pub path_video_active: Vec<PathBuf>, // path checked for loading
    pub path_video_selected: Vec<PathBuf>, // temp path, not checked for loading
    /// Path to dir to search.
    pub path_dir_active: Option<PathBuf>,
    pub path_dir_selected: Option<PathBuf>,
    // /// Path to FIT or GPMF-file.
    // pub(crate) path_telemetry_selected: Option<PathBuf>,
    // pub(crate) path_telemetry_current: Option<PathBuf>,
    /// Path to ELAN-file.
    pub path_eaf_active: Option<PathBuf>,
    pub path_eaf_selected: Option<PathBuf>,
    /// Path to ffmpeg binary.
    pub path_ffmpeg: Option<PathBuf>,
    /// Path to output directory (video, wav, ELAN exports).
    pub path_export_dir: Option<PathBuf>,
    // pub path_export_mp4: Option<PathBuf>,
    // pub path_export_wav: Option<PathBuf>,
    // pub path_export_eaf: Option<PathBuf>,
    // pub path_export_kml: Option<PathBuf>,
    // pub path_export_geojson: Option<PathBuf>,

    // // MAIN CONTENT SELECTOR
    // pub(crate) content_selected: Content,
    // pub(crate) content_current: Content,

    // // LOAD DATA
    // /// Whether to load data/clips for
    // /// the entire session.
    // pub scope_selected: Scope,
    // pub scope_current: Scope,

    // // PLOT SETTINGS/STATE
    // pub plot_type: PlotType,
    // pub lock_x: bool,
    // pub lock_y: bool,
    // pub ctrl_to_zoom: bool,
    // // shift_to_horizontal: false,
    // pub shift_to_lock_x: bool,
    // pub alt_to_lock_y: bool,
    // pub redraw: bool,
    // pub auto_bounds: bool,
    // pub zoom_speed: f32,
    // pub scroll_speed: f32,

    // GEO SETTINGS
    pub geotype_active: GeoType,
    pub geotype_selected: GeoType,
    // GoPro/GPMF:
    pub gps_satellite_lock_level_active: u32,
    pub gps_satellite_lock_level_selected: u32,

    pub gps_dilution_of_precision_active: f64,
    pub gps_dilution_of_precision_selected: f64,
    // // insta360
    // // insta360 X4 (and presumably other models)
    // // logs duplicate points down to logged datetime.
    // // Whether this is a bug or a feature is unknown.
    // // Sometimes one may want these preserved for
    // // debugging, but usually they create lots of noise.
    // pub(crate) gps_preserve_duplicate_points: bool,

    // DOWNSAMPLE IMU DATA
    pub downsample_selected_imu: usize,
    pub downsample_current_imu: usize,
    pub downsample_selected_geo: usize,
    pub downsample_current_geo: usize,

    pub plot_auto_bounds: bool,

    // EXPORT SETTINGS/STATE
    pub eaf_export_dialog: bool,
    // pub eaf_export_complete: bool,
    pub eaf_export_all: bool,
    pub eaf_export_geo: bool,
    pub eaf_export_geo_dop: bool,
    pub eaf_export_geo_lock: bool,
    pub eaf_export_imu_accelerometer: bool,
    pub eaf_export_imu_gyroscope: bool,
    pub eaf_export_open_dialog: bool,
    /// Separate export toggle if only exporting geo-data
    pub geo_export_open_dialog: bool,
    pub geo_update_geopackage_open_dialog: bool,
    pub geo_annotation_dialog_open: bool,
    // pub geo_annotation_index: bool,
    pub plot_export_open_dialog: bool,
    pub plot_export_path: Option<PathBuf>,

    pub summary_dialog_open: bool,
    pub export_dialog_open: bool,
    pub info_dialog_open: bool,
    pub notification: Option<String>,
    pub status_export: Export,
    pub status_error: Option<String>,
}

impl GeoElanState {
    pub fn init(ctx: egui::Context) -> GeoElanState {
        Self {
            view: Default::default(),
            view_info: Default::default(),
            view_geo: Default::default(),
            cache: GeoElanCache::init(ctx),

            source: Source::default(),
            source_file: None,
            source_file_active: None,
            source_dir: None,
            source_dir_active: None,
            source_locate_files: false,

            eaf_file: None,
            eaf_tier: None,
            eaf_tier_filtered: None,
            eaf_tier_filtered_index_selected: None,
            eaf_tier_filtered_index_active: None,
            eaf_tier_names: Vec::new(),

            geopackage: None,
            geopackage_path: None,
            geopackage_layer: None,
            geopackage_layers: Vec::new(),

            path_video_active: Default::default(),
            path_video_selected: Default::default(),
            path_dir_active: Default::default(),
            path_dir_selected: Default::default(),
            path_eaf_active: Default::default(),
            path_eaf_selected: Default::default(),
            path_ffmpeg: Default::default(),
            path_export_dir: Default::default(),
            // path_export_mp4: Default::default(),
            // path_export_wav: Default::default(),
            // path_export_eaf: Default::default(),
            // path_export_kml: Default::default(),
            // path_export_geojson: Default::default(),
            geotype_active: GeoType::Point,
            geotype_selected: GeoType::Point,
            gps_satellite_lock_level_selected: Default::default(),
            gps_satellite_lock_level_active: Default::default(),
            gps_dilution_of_precision_selected: Default::default(),
            gps_dilution_of_precision_active: Default::default(),
            // downsample all IMU data 10 times, egui_plot's buffer
            downsample_selected_imu: 10,
            downsample_current_imu: 10,
            // preserve geo data unless user chooses to downsample
            downsample_selected_geo: 1,
            downsample_current_geo: 1,
            plot_auto_bounds: Default::default(),

            eaf_export_dialog: Default::default(),
            // eaf_export_status: Default::default(),
            eaf_export_all: Default::default(),
            eaf_export_geo: Default::default(),
            eaf_export_geo_dop: Default::default(),
            eaf_export_geo_lock: Default::default(),
            // eaf_export_imu: Default::default(),
            eaf_export_imu_accelerometer: Default::default(),
            eaf_export_imu_gyroscope: Default::default(),
            eaf_export_open_dialog: Default::default(),
            geo_export_open_dialog: Default::default(),
            geo_update_geopackage_open_dialog: Default::default(),
            geo_annotation_dialog_open: Default::default(),
            plot_export_open_dialog: Default::default(),
            plot_export_path: Default::default(),

            summary_dialog_open: Default::default(),
            export_dialog_open: Default::default(),
            info_dialog_open: Default::default(),
            notification: Default::default(),
            // status_export: ExportStatus::Ready,
            status_export: Export::default(),
            status_error: None,
        }
    }

    pub fn with_view(self, view: &GeoElanView) -> Self {
        Self {
            view: view.to_owned(),
            ..self
        }
    }

    pub fn set_source(&mut self, source: Source, ctx: egui::Context) -> Result<(), GeoElanError> {
        self.source = source;
        self.cache_map(ctx)?;
        if let Some(max) = self.dilution_of_precision_max() {
            self.gps_dilution_of_precision_active = max;
            self.gps_dilution_of_precision_selected = max;
        }
        if let Some(min) = self.satellite_lock_level_min() {
            self.gps_satellite_lock_level_active = min as u32;
            self.gps_satellite_lock_level_selected = min as u32;
        }
        self.cache_summary();
        Ok(())
    }

    /// Returns tier ID if an ELAN tier is set and if not
    /// the source's basename or, if that is also not available, geotype.
    /// Used in filenames.
    pub fn name(&self) -> String {
        match self.eaf_tier.as_ref() {
            Some(tier) => tier.tier_id.to_owned(),
            None => self
                .source()
                .basename()
                .unwrap_or(self.cache.map.geoshape.geotype().to_string())
        }
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn geocluster(&self) -> &GeoCluster {
        &self.cache.map.geocluster
    }

    /// Returns geo shape with geotype as set in state.
    pub fn geoshape(&self) -> &GeoShape {
        &self.cache.map.geoshape
    }

    /// Generate geoshape with points
    /// from original geocluster.
    ///
    /// Prunes points according to current
    /// satellite lock level and diltion of precision values.
    pub fn geoshape_raw(&self, downsample_factor: Option<usize>) -> GeoShape {
        self
            .geocluster()
            .to_owned()
            .prune(Some(self.gps_satellite_lock_level_active), Some(self.gps_dilution_of_precision_selected))
            .to_geoshape(None, &GeoType::Point, downsample_factor)
    }

    pub fn geotype(&self) -> &GeoType {
        &self.cache.map.geotype()
    }

    pub fn source_mut(&mut self) -> &mut Source {
        &mut self.source
    }

    pub fn export_dir(&self) -> Option<&Path> {
        self.path_export_dir
            .as_deref()
            .or_else(|| self.source().parent())
    }

    pub fn clear_export_dir(&mut self) {
        self.path_export_dir = None;
    }

    pub fn export_file(&self, extension: &str, suffix: Option<&str>) -> Result<PathBuf, GeoElanError> {
        match self.export_dir() {
            Some(dir) => {
                let path = self.source().export_file_path(dir, extension, true)?;
                match suffix {
                    Some(s) => Ok(affix_file_name(&path, None, Some(s), None, None)),
                    None => Ok(path),
                }
            },
            None => Err(GeoElanError::ExportDirNotSet),
        }
    }

    pub fn cache_summary(&mut self) {
        self.cache.with_summary_mut(&self.source);
    }

    pub fn cache_map(&mut self, ctx: egui::Context) -> Result<(), GeoElanError> {
        self.cache.with_map_mut(&mut self.source, ctx)
    }

    pub fn dilution_of_precision_min(&self) -> Option<f64> {
        self.cache.map.dilution_of_precision_min
    }

    pub fn dilution_of_precision_max(&self) -> Option<f64> {
        self.cache.map.dilution_of_precision_max
    }

    pub fn satellite_lock_level_min(&self) -> Option<SatelliteLockLevel> {
        self.cache.map.satellite_lock_level_min
    }

    pub fn satellite_lock_level_max(&self) -> Option<SatelliteLockLevel> {
        self.cache.map.satellite_lock_level_max
    }

    pub fn clear_source_dir(&mut self) {
        self.source_dir = None;
        self.source_dir_active = None;
    }

    ///
    pub fn clear_source_file(&mut self) {
        self.source_file = None;
        self.source_file_active = None;
    }

    pub fn clear_ffmpeg(&mut self) {
        self.path_ffmpeg = None;
    }

    pub fn clear_eaf(&mut self) {
        self.path_eaf_active = None;
        self.path_eaf_selected = None;
        self.eaf_file = None;
        self.eaf_tier = None;
        self.eaf_tier_filtered = None;
        self.eaf_tier_filtered_index_active = None;
        self.eaf_tier_filtered_index_selected = None;
        self.eaf_tier_names = Vec::new();
        self.cache.map.reset(false, None);
    }

    /// Clears selected tier
    /// and the corresponding filtered tier.
    pub fn clear_tier(&mut self) {
        self.eaf_tier = None;
        self.eaf_tier_filtered = None;
        self.eaf_tier_filtered_index_active = None;
        self.eaf_tier_filtered_index_selected = None;
        self.cache.map.reset(false, None);
    }

    pub fn filtered_tier(&self) -> Option<Tier> {
        let tier = self.eaf_tier.as_ref()?;
        let index = self.eaf_tier_filtered_index_selected?;
        let annotation = tier.annotations.get(index)?;

        return Some(Tier {
            annotations: vec![annotation.to_owned()],
            ..tier.to_owned()
        })
    }

    /// Sets filtered ELAN tier and sets
    /// selected annotation (index) to active.
    pub fn set_filtered_tier(&mut self) {
        self.eaf_tier_filtered = self.filtered_tier();
    }

    /// Clears filtered ELAN tier and annotation index.
    /// Sets map reload to true.
    pub fn clear_filtered_tier(&mut self) {
        self.eaf_tier_filtered = None;
        self.eaf_tier_filtered_index_active = None;
        self.eaf_tier_filtered_index_selected = None;
        self.cache.map.reset(true, self.eaf_tier.as_ref());
    }

    pub fn write_eaf(&mut self) -> Result<PathBuf, GeoElanError> {
        let export_dir = self
            .export_dir()
            .map(|dir| dir.to_path_buf());
        // println!("state.write_eaf: Export dir {:?}", export_dir);
        cam2eaf_single(
            &mut self.source,
            export_dir.as_deref(),
            self.path_ffmpeg.as_deref(),
            self.eaf_export_geo,
            Some(self.gps_satellite_lock_level_active),
            Some(self.gps_dilution_of_precision_active),
            // Some(self.downsample_current_geo),
            Some(10),
            // self.eaf_export_imu,
            self.eaf_export_imu_accelerometer,
            self.eaf_export_imu_gyroscope,
            // Some(self.downsample_current_imu),
            Some(20),
        )
    }

    /// Write KML with currently set geotype.
    pub fn write_kml(&self, cdata: bool) -> Result<PathBuf, GeoElanError> {
        let suffix = format!("-{}", self.geotype().to_string());
        let path = self.export_file("kml", Some(&suffix))?;
        self.cache.map.geoshape.kml_write(Some(&self.name()), cdata, &path)?;
        Ok(path)
    }

    /// Write KML with points.
    pub fn write_kml_raw(&self, downsample_factor: Option<usize>) -> Result<PathBuf, GeoElanError> {
        let path = self.export_file("kml", None)?;
        self.geoshape_raw(downsample_factor).kml_write(Some(&self.name()), false, &path)?;
        Ok(path)
    }

    /// Write GeoJSON with currently set geotype.
    pub fn write_geojson(&self) -> Result<PathBuf, GeoElanError> {
        let suffix = format!("-{}", self.geotype().to_string());
        let path = self.export_file("geojson", Some(&suffix))?;
        self.cache.map.geoshape.geojson_write(false, &path)?;
        Ok(path)
    }

    /// Write GeoJSON with points.
    pub fn write_geojson_raw(&self, downsample_factor: Option<usize>) -> Result<PathBuf, GeoElanError> {
        let path = self.export_file("geojson", None)?;
        self.geoshape_raw(downsample_factor).geojson_write(false, &path)?;
        Ok(path)
    }

    /// Write GPX with currently set geotype.
    pub fn write_gpx(&self) -> Result<PathBuf, GeoElanError> {
        let suffix = format!("-{}", self.geotype().to_string());
        let path = self.export_file("gpx", Some(&suffix))?;
        let device = self.source().device().as_str();
        self.cache.map.geoshape.gpx_write(Some(&self.name()), Some(device), &path)?;
        Ok(path)
    }

    /// Write GPX with points.
    pub fn write_gpx_raw(&self, downsample_factor: Option<usize>) -> Result<PathBuf, GeoElanError> {
        let path = self.export_file("gpx", None)?;
        let device = self.source().device().as_str();
        self.geoshape_raw(downsample_factor).gpx_write(Some(&self.name()), Some(device), &path)?;
        Ok(path)
    }

    /// Write GeoPackage with currently set geotype.
    pub fn write_geopackage(&self) -> Result<PathBuf, GeoElanError> {
        let suffix = format!("-{}", self.geotype().to_string());
        let path = self.export_file("gpkg", Some(&suffix))?;
        self.cache.map.geoshape.geopackage_write(&self.name(), &path)?;
        Ok(path)
    }

    /// Write GeoPackage with currently set geotype.
    pub fn write_geopackage_raw(&self, downsample_factor: Option<usize>) -> Result<PathBuf, GeoElanError> {
        let path = self.export_file("gpkg", None)?;
        self.geoshape_raw(downsample_factor).geopackage_write(&self.name(), &path)?;
        Ok(path)
    }

    /// Update exisrting GeoPackage from current geoshape.
    pub fn update_geopackage(&self, geopackage: &Gpkg, layer_name: &str) -> Result<(), GeoElanError> {
        self.cache.map.geoshape.geopackage_update(geopackage, layer_name)
    }

    pub fn reload_map_tier(&self) -> bool {
        self.cache.map.geotypes.selected != self.cache.map.geotypes.active
        || self.eaf_tier_filtered_index_selected != self.eaf_tier_filtered_index_active
    }

    pub fn reload_map_gopro(&self) -> bool {
        self.gps_satellite_lock_level_selected != self.gps_satellite_lock_level_active
        || self.gps_dilution_of_precision_selected != self.gps_dilution_of_precision_active
    }

    pub fn reload_map_any(&self) -> bool {
        self.gps_satellite_lock_level_selected != self.gps_satellite_lock_level_active
        || self.gps_dilution_of_precision_selected != self.gps_dilution_of_precision_active
        || self.cache.map.geotypes.selected != self.cache.map.geotypes.active
        || self.eaf_tier_filtered_index_selected != self.eaf_tier_filtered_index_active
    }

    /// Run after reloading map.
    /// Sets all active values to that of selected values.
    /// Sets reload_mapdata to false.
    pub fn reload_map_reset(&mut self) {
        self.gps_satellite_lock_level_active = self.gps_satellite_lock_level_selected;
        self.gps_dilution_of_precision_active = self.gps_dilution_of_precision_selected;
        self.cache.map.geotypes.active = self.cache.map.geotypes.selected.to_owned();
        self.eaf_tier_filtered_index_active = self.eaf_tier_filtered_index_selected;

        self.cache.map.reload_mapdata = false;
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub enum GeoElanView {
    #[default]
    Init,
    Plot,
    Map,
}

/// Info modal tabs
#[derive(Debug, Default, Clone, PartialEq)]
pub enum GeoElanViewInfo {
    // #[default]
    #[default]
    Usage,
    GeoShape,
    Devices,
    Elan,
    Gps,
    FFmpeg,
    About,
}

/// Info modal tabs
#[derive(Debug, Default, Clone, PartialEq)]
pub enum GeoElanViewGeo {
    // #[default]
    #[default]
    Export,
    Update,
}

// #[derive(Default)]
pub struct GeoElanCache {
    // Match against relevant data type
    // in e.g. plot.
    pub selected: DataType,
    // Plot x-axis (count, time, distance)
    pub selected_x_axis: DataType,
    pub map: GeoElanMap,
    pub summary: GeoElanSummary,
    pub plot: GeoElanPlot,
}

impl GeoElanCache {
    pub fn init(ctx: egui::Context) -> GeoElanCache {
        let point = GeoPoint::from(geo_types::Point::new(5.8528, 51.8425));
        let cluster = GeoCluster::from_points(&[point.clone()]);
        Self {
            selected: DataType::None,
            selected_x_axis: DataType::Count,
            map: GeoElanMap::new(
                ctx.clone(),
                &cluster,
                None,
                None,
                None,
            ),
            summary: GeoElanSummary::default(),
            plot: GeoElanPlot::default(),
        }
    }

    pub fn summary(&self) -> &GeoElanSummary {
        &self.summary
    }

    pub fn summary_mut(&mut self) -> &mut GeoElanSummary {
        &mut self.summary
    }

    pub fn with_summary(self, source: &Source) -> Self {
        Self {
            summary: GeoElanSummary::new(source, self.map.geocluster.len()),
            ..self
        }
    }

    pub fn with_summary_mut(&mut self, source: &Source) {
        self.summary = GeoElanSummary::new(source, self.map.geocluster.len());
    }

    pub fn with_map_mut(
        &mut self,
        source: &mut Source,
        ctx: egui::Context
    ) -> Result<(), GeoElanError> {
        let cluster = source.geo(
            None,
            None,
        )?;
        self.map = GeoElanMap::new(
            ctx,
            &cluster,
            None,
            None,
            None,
        );
        Ok(())
    }

    // pub fn map(&self) -> Option<> {}

    pub fn geojson(&self) -> GeoJson {
        self.map.geoshape.geojson(false)
    }
    // pub fn plot(&self) -> Option<> {}
}
