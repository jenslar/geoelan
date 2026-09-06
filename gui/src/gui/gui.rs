use std::{path::Path, process::Command};

use geoelan_lib::{GeoElanError, Gpkg, Source, support::GPKG_EXT};

use crate::{bold_font, bold_font_label, gui::{
    Export, ExportStatus, GeoElanState, GeoElanSummary, generate_bottom_panel, panels::{generate_central_panel, generate_top_panel}, state::{GeoElanView, GeoElanViewGeo, GeoElanViewInfo}}};

pub struct GeoElanGui {
    /// `egui` context.
    pub context: egui::Context,

    pub state: GeoElanState,
    // pub data: GeoElanData,

    // Status field,
    // displaying errors
    // data loding etc.
    // pub status_main: String,
    // pub status_export: String,
    // pub error: Option<String>,
}

// impl Default for GeoElanGui {
//     fn default() -> Self {
//         Self {
//             context: Default::default(),
//             // source: Source::default(),
//             state: GeoElanState::init(),
//             data: Default::default(),
//             status_main: Default::default(),
//             status_export: Default::default()
//         }
//     }
// }

impl GeoElanGui {
    pub fn new(context: egui::Context) -> GeoElanGui {
        Self {
            context: context.to_owned(),
            state: GeoElanState::init(context.to_owned()),
            // status_main: Default::default(),
            // status_export: Default::default(),
            // error: None
        }
    }

    pub fn reset(&mut self, ctx: egui::Context) {
        self.context = Default::default();
        self.state = GeoElanState::init(ctx.to_owned());
        self.clear_notification();
    }

    pub fn state(&self) -> &GeoElanState {
        &self.state
    }

    pub fn view(&self) -> &GeoElanView {
        &self.state.view
    }

    pub fn source_load(&mut self) {
        if let Some(source_file) = self.state.source_file.take() {
            let result = Source::new(
                &source_file,
                self.source_dir(),
                &self.source_scope()
            );
            match result {
                Ok(s) => {
                    self.state.status_export = Export::ready(None);
                    match self.state.set_source(s, self.context.clone()) {
                        Ok(_) => {
                            self.state.summary_dialog_open = true;
                            self.state.view = GeoElanView::Map;
                        },
                        Err(err) => self.set_error(&format!("Failed to load source: {err}")),
                    }
                },
                Err(e) => self.set_error(&format!("Failed to load source: {e}")),
            }
        };
    }

    /// Open GUI file explorer at path
    /// for current platform.
    pub fn open_dir(&self, dir: &Path) -> Result<(), GeoElanError> {
        if cfg!(target_os = "macos") {
            let _ = Command::new("open")
                    .arg(&dir.display().to_string())
                    .spawn()?;
        }
        if cfg!(target_os = "windows") {
            let _ = Command::new("explorer")
                    .arg(&dir.display().to_string())
                    .spawn()?;
        }
        if cfg!(target_os = "linux") {
            let _ = Command::new("xdg-open")
                    .arg(&dir.display().to_string())
                    .spawn()?;
        }
        Ok(())
    }

    pub fn source_dir(&self) -> Option<&Path> {
        self.state.source_dir.as_deref()
    }

    pub fn source_scope(&self) -> geoelan_lib::Scope {
        match self.state().source_locate_files {
            true => geoelan_lib::Scope::Session,
            false => geoelan_lib::Scope::File,
        }
    }

    pub fn set_notification(&mut self, message: &str) {
        self.state.notification = Some(message.to_owned());
    }

    pub fn get_notification(&self) -> Option<&str> {
        self.state.notification.as_deref()
    }

    pub fn clear_notification(&mut self) {
        self.state.notification = None;
    }

    pub fn take_notification(&mut self) -> Option<String> {
        self.state.notification.take()
    }

    pub fn set_error(&mut self, error: &str) {
        self.state.status_error = Some(error.to_string());
    }

    pub fn get_error(&self) -> Option<&str> {
        self.state.status_error.as_deref()
    }

    pub fn clear_error(&mut self) {
        self.state.status_error = None;
    }

    pub fn take_error(&mut self) -> Option<String> {
        self.state.status_error.take()
    }

    pub fn summary(&self) -> &GeoElanSummary {
        self.state.cache.summary()
    }

    // pub fn export(&self) {
    //     match self.state.status_export.status() {
    //         ExportStatus::Ready => todo!(),
    //         ExportStatus::Success => todo!(),
    //         ExportStatus::ExportElan => todo!(),
    //         ExportStatus::ExportGeoJson => todo!(),
    //         ExportStatus::ExportKml => todo!(),
    //         ExportStatus::ExportGpx => todo!(),
    //         ExportStatus::ExportGeoPackage => todo!(),
    //         ExportStatus::Processing(export_status) => todo!(),
    //         ExportStatus::Fail(_) => todo!(),
    //     }
    // }
}

impl eframe::App for GeoElanGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Panels that are always visible
        // Content selector
        generate_top_panel(self, ui);
        // Import + status panel
        generate_bottom_panel(self, ui);

        // Dynamicly visible panels go here, e.g. sidebars for plot

        // Main content, will use whatever space is left
        // Anything else need to be loaded before the central panel or it won't display.
        generate_central_panel(self, ui);

        if let Some(error) = self.get_error().map(String::from) {
            egui::Modal::new(egui::Id::new("error-dialog"))
                // .area(Area::new(egui::Id::new("error-dialog-area")).default_width(100.))
                .show(ui, |ui| {
                    // ui.label(&format!("Error:"));
                    ui.label(error);
                    ui.add_space(10.);
                    if ui.button("Close").clicked() {
                        self.clear_error();
                    }
                });
        } else if let Some(notification) = self.get_notification().map(String::from) {
            egui::Modal::new(egui::Id::new("notification-dialog"))
                .show(ui, |ui| {
                    ui.label(notification);
                    ui.add_space(10.);
                    if ui.button("Close").clicked() {
                        self.clear_notification();
                    }
                });
        } else if self.state.summary_dialog_open {
            egui::Modal::new(egui::Id::new("summary-dialog"))
                .show(ui, |ui| {
                    self.state.cache.summary().show(ui);
                    ui.add_space(20.);
                    if ui.button("Close").clicked() {
                        self.state.summary_dialog_open = false;
                    }
                });
        } else if self.state.export_dialog_open {
            egui::Modal::new(egui::Id::new("export-dialog"))
                .show(ui, |ui| {
                    ui.heading("Export options");

                    ui.checkbox(&mut self.state.eaf_export_geo, "Geo-tier")
                        .on_hover_text("Insert geo-coordinates as annotations on a tier (downsampled 10 times).");
                    ui.add_enabled_ui(self.state().source().device().is_gopro(), |ui| {
                        ui.checkbox(&mut self.state.eaf_export_geo_dop, "Dilution of precision")
                            .on_hover_text("Insert dilution of precision as timeseries. For GoPro devices only.");
                        ui.checkbox(&mut self.state.eaf_export_geo_lock, "Satellite lock level")
                            .on_hover_text("Insert satellite lock level as timeseries. For GoPro devices only.");
                    });

                    ui.checkbox(&mut self.state.eaf_export_imu_accelerometer, "Accelerometer")
                        .on_hover_text("Insert accelerometer data as timeseries (downsampled 20 times).");
                    ui.checkbox(&mut self.state.eaf_export_imu_gyroscope, "Gyroscope")
                        .on_hover_text("Insert gyroscope data as timeseries (downsampled 20 times).");

                    ui.label("Export status:");
                    match &self.state.status_export.status() {
                        ExportStatus::Ready {context} => match context.as_deref() {
                            Some(c) => {ui.label(c);},
                            None => {ui.label("Ready to export");},
                        },
                        ExportStatus::Success {context} => match context.as_deref() {
                            Some(c) => {ui.label(&format!("Export succeeded: {c}"));},
                            None => {ui.label("Export succeeded");},
                        },
                        ExportStatus::Processing(next) => {
                            ui.label(&format!("Exporting {}...", next.to_string()));
                            self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_status(next);
                        },
                        ExportStatus::ExportElan => match self.state.write_eaf() {
                                Ok(dir) => self.state.status_export = self.state.status_export
                                    .to_owned()
                                    .with_root(&dir)
                                    .with_processing_status(&ExportStatus::ExportGeoJson),
                                Err(err) => self.state.status_export = self.state.status_export
                                    .to_owned()
                                    .fail(&err),
                        },
                        ExportStatus::ExportGeoJson => match self.state.write_geojson() {
                            Ok(_) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_processing_status(&ExportStatus::ExportKml),
                            Err(err) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .fail(&err),
                        },
                        ExportStatus::ExportKml => match self.state.write_kml(false) {
                            Ok(_) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_processing_status(&ExportStatus::ExportGpx),
                            Err(err) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .fail(&err),
                        },
                        ExportStatus::ExportGpx => match self.state.write_gpx() {
                            Ok(_) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_processing_status(&ExportStatus::ExportGeoPackage),
                            Err(err) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .fail(&err),
                        },
                        ExportStatus::ExportGeoPackage => match self.state.write_geopackage() {
                            Ok(_) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_processing_status(&ExportStatus::Success {context: None}),
                            Err(err) => self.state.status_export = self.state.status_export
                                .to_owned()
                                .fail(&err),
                        },
                        ExportStatus::Fail {context} => {
                            let msg = format!("Export failed: {context}");
                            self.set_error(&msg);
                            self.state.export_dialog_open = false;
                        },
                    };

                    ui.add_space(10.);
                    ui.horizontal_centered(|ui| {
                        if ui.button("Export").on_hover_text("Start export with selected options.").clicked() {
                            self.state.status_export = self.state.status_export
                                .to_owned()
                                .with_processing_status(&ExportStatus::ExportElan);
                        };

                        if ui.button("Close").clicked() {
                            self.state.export_dialog_open = false;
                        }

                        if let Some(dir) = self.state.status_export.dir_success() {
                            if ui.button("Show files").on_hover_text("Open export folder").clicked() {
                                if let Err(err) = self.open_dir(&dir) {
                                    self.set_error(&format!("Failed to open export folder: {err}"));
                                    self.state.eaf_export_dialog = false;
                                };
                            }
                        }
                    });
                });
        } else if self.state.info_dialog_open {
            egui::Modal::new(egui::Id::new("info-dialog"))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::Usage, "Using GeoELAN");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::GeoShape, "Selecting geo shape");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::Elan, "ELAN");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::Gps, "GPS");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::FFmpeg, "FFmpeg");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::Devices, "Supported devices");
                       ui.selectable_value(&mut self.state.view_info, GeoElanViewInfo::About, "About GeoELAN");
                    });

                    ui.separator();
                    ui.add_space(20.);

                    match &self.state.view_info {
                        GeoElanViewInfo::Usage => {
                            ui.heading("Geo-reference ELAN annotations");

                            ui.add_space(20.);

                            ui.label("In short, you need an ELAN file with spatial features annotated on a separate tier. You can use GeoELAN to join clips and generate an ELAN file (see step 1. below), or do it manually. Eitherway, GeoELAN requires the original video files.");
                            ui.add_space(10.);
                            ui.label("GeoELAN can only use the original video files so ensure you preserve these.");
                            bold_font_label(ui, "Joining or converting video clips will discard embedded telemetry, such as the GPS log, thus making the joined video unusable in GeoELAN.", None);

                            ui.add_space(20.);
                            ui.separator();
                            ui.add_space(20.);

                            egui::ScrollArea::vertical().max_height(400.).show(ui, |ui| {
                                bold_font_label(ui, "1. Import primary data", None);
                                ui.add_space(10.);
                                ui.label("Under 'Import source files' click 'Video' or drag-and-drop a supported video clip onto the GeoELAN window. Ensure this is the original clip and not a converted variant. Clips can be renamed, GeoELAN will still be able to locate them.");
                                ui.add_space(10.);
                                ui.label("Automatically locate files:");
                                ui.add_space(10.);
                                ui.label("Optionally click 'Folder' or drag-and-drop a folder to search for remaining clips in the recording session. Defaults to the parent folder for the selected source clip in step 1.");
                                ui.add_space(10.);
                                ui.label("Check 'Locate files' to find and merge telemetry for the entire recording session. In step 2. below, imported clips will be joined before linking the video in ELAN.");

                                ui.add_space(10.);
                                ui.separator();
                                ui.add_space(10.);

                                bold_font_label(ui, "2. Export ELAN file with joined clips", None);
                                ui.add_space(10.);
                                ui.label("Under 'Export ELAN file', click FFmpeg and select the FFmpeg executable (see the FFmpeg section above). Currently this must be done each time you run GeoELAN. This behaviour may change in a later version. The FFmpeg executable can also be dropped onto the GeoELAN window and will be recognised as long as it is named either 'ffmpeg' (macOS, Linux) or 'ffmpeg.exe' (Windows)");
                                ui.add_space(10.);
                                ui.label("Next, click 'Folder' to select where to export the resulting files.");
                                ui.add_space(10.);
                                ui.label("Under 'Export ELAN file', click 'Export' to generate an ELAN file with automatically joined and linked clips and optionally inserted telemetry.");

                                ui.add_space(10.);
                                ui.separator();
                                ui.add_space(10.);

                                bold_font_label(ui, "3. Annotate spatial features in ELAN", None);
                                ui.label("Annotate features you wish to geo-reference. Create a new tier for each type of feature you wish to annotate. This will make easier to isolate specific features when selecting geo-shape.");

                                ui.add_space(10.);
                                ui.separator();
                                ui.add_space(10.);

                                bold_font_label(ui, "4. Re-import video", None);
                                ui.add_space(10.);
                                ui.label("Repeate steps 1-3 if you closed GeoELAN.");

                                ui.add_space(10.);
                                ui.separator();
                                ui.add_space(10.);

                                bold_font_label(ui, "5. Geo-reference annotations", None);
                                ui.add_space(10.);
                                ui.label("Select the 'Map' view and select or drag-and-drop the annotated ELAN-file.");
                                ui.add_space(10.);
                                ui.label("Select a tier with spatial features from the list in the panel to the right.");
                                ui.add_space(10.);
                                ui.label("Optional: GoPro devices log values that represent GPS 'quality'. The initial state is set to include all points. Dilution of precision should ideally be below < 5, and satellite lock level 3D (i.e. the camera had a line-of-sight to enough satellites to derive altitude). Recording situtations with dense overhead vegetation or tall buildings will usually change these for the worse. However, points are often still usable outside of ideal values, so you may have to set these higher/lower to include the points you need. Filter as necessary. Changes will be applied live and preserved when exporting.");
                                ui.add_space(10.);
                                ui.label("Set the relevant 'geo shape'. Changes will be applied live, but shapes represented by linestrings will still display as points on the map. The exported files will have the correct geometry applied. See the 'Selecting geo-shape tab for more information'.");
                                ui.add_space(10.);
                                ui.label("Click 'Export geo-data' in the bottom panel and select file formats.");
                            });
                        },
                        GeoElanViewInfo::GeoShape => {
                            ui.heading("Selecting geo-shape");

                            ui.add_space(20.);

                            ui.label("'Geo-shape' refers to the geometrical shape that will be applied when exporting geo data, such as point clusters or linestrings.");
                            ui.add_space(10.);
                            ui.label("When importing an ELAN-file and selecting a tier in GeoELAN, the annotation timespans will be used as a temporal filter over the extracted GPS log. Any logged point with a timestamp that intersects with an annotation's timespan, inherits the annotation value as a description. Depending on which geo-shape you select, points outside of annotation timespans will be discarded when exporting the geo-data.");
                            ui.add_space(10.);
                            ui.label("Note that while the map view currently only shows individual points, not lines even when selected, the exported files will always have the correct geometry applied. Any point with a timestamp that intersects with an ELAN annotation's timespan will inherit the annotation value as a description when exporting geo-data.");

                            ui.add_space(20.);
                            ui.separator();
                            ui.add_space(20.);

                            egui::ScrollArea::vertical().max_height(350.).show(ui, |ui| {

                                bold_font_label(ui, "point", None);
                                ui.add_space(10.);
                                ui.label("Single point cluster. Includes all logged points.");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                bold_font_label(ui, "point-marked", None);
                                ui.add_space(10.);
                                ui.label("Multiple point clusters. Includes points with timestamps that intersect with an ELAN annotation's timespan, and discards points that do not. That is, the number of point clusters correspond to the number of annotations in selected tier.");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                bold_font_label(ui, "point-marked-single", None);
                                ui.add_space(10.);
                                ui.label("Individual points. Similar to 'point-marked', with the difference that each point cluster will be averaged into a single point. For e.g. representing a feature on-site, such as a place, a plant or landscape feature where its name was recorded or a description was annotated. The number of points correspond to the number of annotations in selected tier.");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                bold_font_label(ui, "line", None);
                                ui.add_space(10.);
                                ui.label("A single line string (a.k.a. poly-line). Includes all logged points and generates a line string when exported.");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                bold_font_label(ui, "line-marked", None);
                                ui.add_space(10.);
                                ui.label("Multiple line strings. Includes points with timestamps that intersect with an ELAN annotation's timespan, and discards points that do not. A line string is generated from each resulting point cluster.");
                            });
                        },
                        GeoElanViewInfo::Devices => {
                            ui.heading("Supported devices");

                            ui.add_space(20.);

                            ui.label("Currently supported devices are a somewhat recent GoPro camera and insta360 X-series cameras (the 360 cameras). If a model does not work it is usually becase there is not enough test footage available.");

                            egui::ScrollArea::vertical().max_height(400.).show(ui, |ui| {

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                ui.heading("GoPro");

                                ui.add_space(20.);
                                bold_font_label(ui, "Hero Black series", None);
                                ui.add_space(20.);

                                ui.label("GoPro Hero 5 Black and later are supported. The requirement is that the camera has a GPS and logs to GoPro's GPMF telemetry format.");

                                ui.add_space(20.);
                                bold_font_label(ui, "Max series (360 cameras)", None);
                                ui.add_space(20.);

                                ui.label("GoPro's Max series cameras are not fully supported, but may be in a later version. This is related to how the 360 video is projected and selecting viable options for FFmpeg.");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                ui.heading("insta360");

                                ui.add_space(20.);

                                bold_font_label(ui, "X-series (360 cameras)", None);

                                ui.add_space(20.);

                                ui.label("Only insta360 X4, and X5 are known to be compatible. Possibly also X3 but test footage is required to confirm this. Earlier models generate one video file per camera module (with a single video track), whereas later models generate a single video file (with two video tracks).");

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                ui.heading("Garmin");

                                ui.add_space(20.);

                                bold_font_label(ui, "Garmin VIRB", None);

                                ui.add_space(20.);

                                ui.label("Garmin VIRB (discontinued) support has been removed, but may return in a later release.");
                            });
                        },
                        GeoElanViewInfo::Elan => {
                            ui.heading("ELAN");

                            ui.add_space(20.);

                            ui.label("As strongly hinted by its name, the annotation software ELAN is central for GeoELAN's workflows. The reason for this is that ELAN is already a well-established tool for time-aligned multi-media annotations, that allows for a unlimited number of parallel annotation rows. This means transcriptions and annotations that tag spatial features can live in the same file without interfering with each other.");

                            ui.add_space(20.);

                            ui.label("When selecting an ELAN tier in GeoELAN, the annotation timespans within are used as a temporal filter for the logged points.");

                            ui.add_space(20.);

                            ui.label("ELAN is completetly free and developed by The Language Archive at Max Planck Institute for Psycholinguistics in Nijmegen, the Netherlands.");

                            ui.add_space(20.);

                            ui.columns(2, |columns| {
                                columns[0].label("Information");
                                columns[1].hyperlink("https://archive.mpi.nl/tla/elan");
                                columns[0].label("Download");
                                columns[1].hyperlink("https://archive.mpi.nl/tla/elan/download");
                                columns[0].label("Manual");
                                columns[1].hyperlink("https://archive.mpi.nl/tla/elan/documentation");
                            });
                        },
                        GeoElanViewInfo::Gps => {
                            ui.heading("GPS");

                            ui.add_space(20.);

                            ui.label("GPS (or more generally GNSS) is reliant on having satellites in view. Ensure the device has acquired a satellite lock before you record. Depending on the model, some devices log nothing, whereas some log dummy coordinates until a lock has ben acquired.");

                            ui.add_space(10.);

                            ui.label("Make sure the GPS is turned on and has acquired a satellite lock. This may take a couple of minutes or longer, especially if you have not used the camera for a while or have traveled far between uses.");

                            ui.add_space(20.);

                            bold_font_label(ui, "Verifying satellite lock", None);

                            ui.label("It may be difficult to acquire a satellite lock and/or reliably log position in areas with heavy overhead vegetation or dense cities with tall buildings. Using a headstrap mount, instead of a cheststrap mount, sometimes helps.");

                            ui.label("If you have travelled far between uses, the cameras will need additional time to locate satellites. This may take anywhere between a few minutes up to half an hour depending on model, local conditions, and distance travelled since last use.");

                            ui.add_space(10.);

                            ui.label("GoPro");

                            ui.add_space(10.);

                            ui.label("The GPS-icon should be white, not gray. The icon only shows under settings, not on the main screen. Mission 1 series display 'locked' next to the GPS icon.");
                            ui.add_space(10.);
                            ui.label("GoPro devices may log dummy coordinates if no lock has been acquired. GeoELAN will not use these.");
                            ui.add_space(10.);
                            ui.label("GoPro logs GPS 'quality' via two parameters: satellite lock level (No lock, 2D lock, 3D lock), and dilution of precision (how optimally satellites are spread out). insta360 only logs whether it has acquired a satellite lock or not.");

                            ui.add_space(20.);

                            ui.label("insta360");
                            ui.add_space(10.);
                            ui.label("The GPS-icon on the GPS remote should be steady, not blinking.");
                        },
                        GeoElanViewInfo::FFmpeg => {
                            ui.heading("FFmpeg");
                            ui.add_space(20.);

                            ui.label("FFmpeg is a well-established, free command line tool for manipulating audio and video files. It is used for joining clips and required for the ELAN export option.");
                            bold_font_label(ui, "Note that joined clips will no longer have the required telemetry embedded, so always keep the original files.", None);

                            ui.add_space(20.);

                            ui.label("FFmpeg is commonly installed using a package manager such as Homebrew (macOS), WinGet (Windows), or one of the many options for Linux. If a package manager is not a option you can also download FFmpeg directly from the official website and select the executable in the export dialog (you will have to do so everytime you restart GeoELAN).");

                            ui.add_space(20.);

                            bold_font_label(ui, "Note on macOS '.app' version", None);
                            ui.add_space(10.);
                            ui.label("The packaged macOS version has no way of loading the user's shell environment settings, thus the 'ffmpeg' executable can not be located, even when in PATH. For now, drop the FFmpeg executable on the GeoELAN window or select it manually instead.");

                            ui.add_space(20.);

                            ui.columns(3, |columns| {
                                columns[0].label("Download FFmpeg");
                                columns[1].hyperlink("https://ffmpeg.org/download");
                                columns[2].hyperlink_to("Licencse", "https://ffmpeg.org/legal.html");
                            });
                        },
                        GeoElanViewInfo::About => {
                            ui.label("GeoELAN is open-source and free software released under the Apache 2.0 license.");
                            ui.add_space(20.);
                            ui.columns(3, |columns| {
                                columns[1].label("URL");
                                columns[2].label("License");
                            });
                            ui.add_space(10.);
                            ui.columns(3, |columns| {
                                columns[0].label("GeoELAN");
                                columns[1].hyperlink("http://github.com/jenslar/geoelan");
                                columns[2].hyperlink_to("Apache 2.0", "https://github.com/jenslar/geoelan?tab=Apache-2.0-1-ov-file");
                            });
                            ui.add_space(20.);
                            ui.separator();
                            ui.add_space(20.);
                            bold_font_label(ui, "Libraries developed for GeoELAN", None);
                            ui.add_space(20.);
                            ui.columns(3, |columns| {
                                columns[0].label("Read/write ELAN-files");
                                columns[1].hyperlink("http://github.com/jenslar/eaf-rs");
                                columns[2].hyperlink_to("MIT", "https://github.com/jenslar/eaf-rs?tab=MIT-1-ov-file");
                            });
                            ui.add_space(10.);
                            ui.columns(3, |columns| {
                                columns[0].label("Extract GoPro-telemetry");
                                columns[1].hyperlink("http://github.com/jenslar/gpmf-rs");
                                columns[2].hyperlink_to("MIT", "https://github.com/jenslar/gpmf-rs?tab=MIT-1-ov-file");
                            });
                            ui.add_space(10.);
                            ui.columns(3, |columns| {
                                columns[0].label("Extract insta360 telemetry");
                                columns[1].hyperlink("http://github.com/jenslar/insta-rs");
                                columns[2].label("TODO");
                            });
                            ui.add_space(20.);
                            ui.separator();
                            ui.add_space(20.);
                            bold_font_label(ui, "UI font", None);
                            ui.add_space(20.);
                            ui.columns(3, |columns| {
                                columns[0].label("Inter");
                                columns[1].hyperlink("https://github.com/rsms/inter");
                                columns[2].hyperlink_to("OFL-1.1", "https://github.com/rsms/inter?tab=OFL-1.1-1-ov-file")
                            });
                        },
                    }

                    ui.add_space(20.);
                    ui.separator();
                    ui.add_space(20.);
                    if ui.button("Close").clicked() {
                        self.state.view_info = GeoElanViewInfo::Usage;
                        self.state.info_dialog_open = false;
                    }
                });
        } else if self.state.geo_annotation_dialog_open {
            egui::Window::new("Annotations")
                .show(ui, |ui| {
                    ui.label("Select an annotation to highlight the corresponding points with the active geo shape.");
                    ui.label("Close this window to show points for all annotations.");
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(400.).show(ui, |ui| {
                        if let Some(tier) = self.state.eaf_tier.as_ref() {
                            for (i, annotation) in tier.annotations.iter().enumerate() {
                                ui.radio_value(&mut self.state.eaf_tier_filtered_index_selected, Some(i), annotation.value().as_str());
                            }
                        }
                    });
                    if self.state.eaf_tier_filtered_index_selected != self.state.eaf_tier_filtered_index_active {
                        self.state.set_filtered_tier();
                    }

                    if ui.button("Close").clicked() {
                        self.state.clear_filtered_tier();
                        self.state.geo_annotation_dialog_open = false;
                    }
                });
        } else if self.state.geo_export_open_dialog {
            egui::Window::new("Export geo-data")
                .show(ui, |ui| {
                    // TODO add update GeoPackage option
                    // ui.horizontal(|ui| {
                    //     ui.selectable_value(&mut self.state.view_geo, GeoElanViewGeo::Export, "Export")
                    //         .on_hover_text("Export currently selected geo-data.");
                    //     ui.selectable_value(&mut self.state.view_geo, GeoElanViewGeo::Update, "Update")
                    //         .on_hover_text("Update a GeoPackage file with currently selected geo-data.");
                    // });

                    // match &self.state.view_geo {
                    //     GeoElanViewGeo::Export => {
                            ui.heading("Select formats")
                                .on_hover_text("Export geo-data with current settings");

                            ui.checkbox(&mut self.state.status_export.geo_export_kml, "KML");
                            ui.checkbox(&mut self.state.status_export.geo_export_geojson, "GeoJSON");
                            ui.checkbox(&mut self.state.status_export.geo_export_gpx, "GPX");
                            ui.checkbox(&mut self.state.status_export.geo_export_geopackage, "GeoPackage");

                            ui.add_space(10.);
                            ui.label(self.state.status_export.status().context_or_status());
                            ui.add_space(10.);

                            ui.horizontal(|ui| {
                                ui.add_enabled_ui(self.state.status_export.geo_formats_set(), |ui| {
                                    let export_button = ui.button("Export")
                                        .on_hover_text("Export geo-data with current settings to selected file formats.");
                                    if export_button.clicked() {
                                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                            self.state.path_export_dir = Some(path);
                                            if self.state.status_export.geo_export_kml && self.get_error().is_none() {
                                                match self.state.write_kml(false) {
                                                    Ok(path) => if let Some(dir) = path.parent() {
                                                        self.state.status_export.set_root(dir)
                                                    },
                                                    Err(err) => {
                                                        self.set_error(&err.to_string());
                                                        self.state.geo_export_open_dialog = false;
                                                    },
                                                }
                                            }
                                            if self.state.status_export.geo_export_geojson && self.get_error().is_none() {
                                                match self.state.write_geojson() {
                                                    Ok(path) => if let Some(dir) = path.parent() {
                                                        self.state.status_export.set_root(dir)
                                                    },
                                                    Err(err) => {
                                                        self.set_error(&err.to_string());
                                                        self.state.geo_export_open_dialog = false;
                                                    },
                                                }
                                            }
                                            if self.state.status_export.geo_export_gpx && self.get_error().is_none() {
                                                match self.state.write_gpx() {
                                                    Ok(path) => if let Some(dir) = path.parent() {
                                                        self.state.status_export.set_root(dir)
                                                    },
                                                    Err(err) => {
                                                        self.set_error(&err.to_string());
                                                        self.state.geo_export_open_dialog = false;
                                                    },
                                                }
                                            }
                                            if self.state.status_export.geo_export_geopackage && self.get_error().is_none() {
                                                match self.state.write_geopackage() {
                                                    Ok(path) => if let Some(dir) = path.parent() {
                                                        self.state.status_export.set_root(dir)
                                                    },
                                                    Err(err) => {
                                                        self.set_error(&err.to_string());
                                                        self.state.geo_export_open_dialog = false;
                                                    },
                                                }
                                            }
                                            self.state.status_export.set_status(&ExportStatus::Success {context: Some("Export succeeded".to_owned())});
                                        }
                                    };
                                });
                                if ui.button("Close").clicked() {
                                    self.state.geo_export_open_dialog = false;
                                }
                                if let Some(dir) = self.state.status_export.dir_success() {
                                    if ui.button("Show files").on_hover_text("Open export folder").clicked() {
                                        if let Err(err) = self.open_dir(&dir) {
                                            self.set_error(&format!("Failed to open export folder: {err}"));
                                            self.state.geo_export_open_dialog = false;
                                        };
                                    }
                                }
                            });
                        // },
                    //     GeoElanViewGeo::Update => {
                    //         ui.label("Select GeoPackage file to list layers");
                    //         // ui.add_space(20.);
                    //         // if ui.button("GeoPackage").clicked() {
                    //         //     if let Some(path) = rfd::FileDialog::new().add_filter("geopackage", GPKG_EXT).pick_file() {
                    //         //         match Gpkg::open(&path) {
                    //         //             Ok(gpkg) => {
                    //         //                 match gpkg.list_layers() {
                    //         //                     Ok(layers) => self.state.geopackage_layers = layers,
                    //         //                     Err(err) => self.set_error(
                    //         //                         &GeoElanError::map_context(err, "Failed to retrieve GeoPackage layers")
                    //         //                             .to_string()
                    //         //                     ),
                    //         //                 };
                    //         //                 self.state.geopackage = Some(gpkg);
                    //         //                 self.state.geopackage_path = Some(path.to_owned());
                    //         //             },
                    //         //             Err(err) => self.set_error(
                    //         //                 &GeoElanError::map_context(err, "Failed to open GeoPackage")
                    //         //                     .to_string()
                    //         //             ),
                    //         //         }
                    //         //     }
                    //         // }
                    //         // if self.state.geopackage_layer.is_none() {
                    //         //     for layer_name in self.state.geopackage_layers.iter() {

                    //         //     }
                    //         // }
                    //     },
                    // }
                });
        };
    }
}
