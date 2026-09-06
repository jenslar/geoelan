use std::ffi::OsStr;

use egui::{Ui, Vec2};
use geoelan_lib::{Eaf, GeoElanError, eaf::eaf_tier_id_len_list, filename_truncate, support::{ELAN_EXT, VIDEO_EXT}};

use crate::{bold_font, gui::{Export, GeoElanGui, small_button}};

/// Contains file import settings and status.
pub fn generate_bottom_panel(gui: &mut GeoElanGui, ui: &mut Ui) {
    egui::Panel::bottom("bottom-panel")
        .show(ui, |ui| {
            // Check for dropped files
            ui.ctx().input(|input| {
                // if let Some(dropped) = input.raw.dropped_files.first() && let Some(path) = dropped.path().as_deref() {
                // if let Some(dropped) = input.raw.dropped_files.first() && let Some(path) = dropped.path().as_deref() {
                if let Some(dropped) = input.raw.dropped_files.first() {
                    let path = dropped.path();
                    match path.is_file() {
                        true => {
                            match path.extension().map(|p| p.as_encoded_bytes()) {
                                Some(
                                    b"mp4" | b"MP4"
                                    | b"lrv" | b"LRV"
                                    | b"insv" | b"INSV"
                                ) => {
                                    gui.state.source_file = Some(path.to_owned());
                                    gui.state.source_file_active = Some(path.to_owned());
                                    if let Some(dir) = path.parent()  {
                                        gui.state.source_dir = Some(dir.to_owned());
                                        gui.state.source_dir_active = Some(dir.to_owned());
                                    }
                                },
                                Some(b"eaf" | b"EAF") => {
                                    match Eaf::read(path) {
                                        Ok(eaf) => {
                                            gui.state.eaf_tier_names = eaf.tier_id_len();
                                            gui.state.eaf_file = Some(eaf);
                                            gui.state.path_eaf_active = Some(path.to_owned());
                                            gui.state.path_eaf_selected = Some(path.to_owned());
                                            gui.set_notification(&format!("Loaded {}", path.display()));
                                        },
                                        Err(err) => gui.set_error(&format!("Failed to read ELAN-file: {err}")),
                                    }
                                }
                                // Some(_) => gui.set_error(&format!("Incompatible file type '{}'", path.display())),
                                // Drop ffmpeg binary, assuming it has its canonical name ffmpeg or ffmpeg.exe...
                                _ => if let Some(stem) = path.file_stem() && stem == OsStr::new("ffmpeg") {
                                    gui.state.path_ffmpeg = Some(path.to_owned());
                                } else {
                                    gui.set_error("Failed to determine file type.")
                                },
                            }
                        },
                        false => {
                            gui.state.source_dir = Some(path.to_owned());
                            gui.state.source_dir_active = Some(path.to_owned());
                        },
                    }
                }
            });

            // Import buttons and info
            ui.columns(5, |columns| {
                columns[0].label(bold_font("Import source files", None))
                    .on_hover_text("Locate and import source clips. Resolution is matched when locating video clips.");
                columns[0].separator();
                columns[0].horizontal(|ui| {
                    if gui.state.source_file_active.is_none() {
                        let source_button = small_button(
                            ui,
                            Some(60.),
                            "Video",
                            "Select a source video file. Original MP4-file from a supported device.",
                            None
                        );

                        if source_button.clicked() {
                            if let Some(path) = rfd::FileDialog::new().add_filter("video", VIDEO_EXT).pick_file() {
                                gui.state.source_file = Some(path.clone());
                                gui.state.source_file_active = Some(path);
                                if gui.state.source_dir.is_none() {
                                    if let Some(parent_dir) = gui.state.source_file.as_ref().and_then(|f| f.parent()) {
                                        gui.state.source_dir = Some(parent_dir.to_path_buf());
                                        gui.state.source_dir_active = Some(parent_dir.to_path_buf());
                                    }
                                }
                            }
                        }
                    } else {
                        let clear_source_button = small_button(
                            ui,
                            Some(60.),
                            "Clear",
                            "Clear selected source video.",
                            None
                        );

                        if clear_source_button.clicked() {
                            gui.state.clear_source_file();
                            gui.state.clear_source_dir();
                        }
                    }
                    let filename = gui.state.source_file_active
                            .as_deref()
                            .and_then(|path| filename_truncate(path, Some(12), Some("...")))
                            .unwrap_or("Select a video".to_string());
                    let filepath = gui.state.source_file_active
                            .as_deref()
                            .map(|s| s.display().to_string())
                            .unwrap_or("Source file. Original MP4-file from a supported device.".to_owned());
                    ui.label(filename).on_hover_text(&filepath);
                });

                columns[0].horizontal(|ui| {
                    // Selecting new folder always available. Clears if source is cleared.
                    if gui.state.source_dir_active.is_none() {
                        let folder_button = small_button(
                            ui,
                            Some(60.),
                            "Folder",
                            "Select a folder to search for remaining video clips in session",
                            None
                        );
                        if folder_button.clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                gui.state.source_dir = Some(path.clone());
                                gui.state.source_dir_active = Some(path);
                            }
                        }
                    } else {
                        let clear_folder_button = small_button(
                            ui,
                            Some(60.),
                            "Clear",
                            "Clear selected folder.",
                            None
                        );
                        if clear_folder_button.clicked() {
                            gui.state.clear_source_dir();
                        }
                    }
                    let dirname = gui.state.source_dir_active
                            .as_deref()
                            .and_then(|path| filename_truncate(path, Some(12), Some("...")))
                            .unwrap_or("Select a folder".to_owned());
                    let dirpath = gui.state.source_dir_active
                            .as_deref()
                            .map(|s| s.display().to_string())
                            .unwrap_or("Select a folder to search for remaining video clips in session.".to_owned());
                    ui.label(dirname).on_hover_text(&dirpath);
                });

                columns[0].checkbox(&mut gui.state.source_locate_files, "Locate files")
                    .on_hover_text("Attempt to automatically locate all video clips for the recording session. If not checked only the selected video will be used.");

                columns[1].vertical(|ui| {
                    ui.label(bold_font("Export ELAN file", None))
                        .on_hover_text("Export ELAN file with joined video clips");
                    ui.separator();
                    ui.horizontal(|ui| {
                        if gui.state.path_ffmpeg.is_none() {
                            let ffmpeg_button = small_button(
                                ui,
                                Some(60.),
                                "FFmpeg",
                                "Select which FFmpeg binary to use. For more information click 'Help'",
                                None
                            );
                            if ffmpeg_button.clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_file() {
                                    gui.state.path_ffmpeg = Some(path.clone());
                                }
                            }
                        } else {
                            let clear_ffmpeg_button = small_button(ui, Some(60.), "Clear", "Clear FFmpeg path", None);
                            if clear_ffmpeg_button.clicked() {
                                gui.state.clear_ffmpeg();
                            }
                        }
                        let filename = gui.state.path_ffmpeg
                                .as_deref()
                                .and_then(|path| filename_truncate(path, Some(12), Some("...")))
                                .unwrap_or("Select FFmpeg".to_string());
                        let filepath = gui.state.path_ffmpeg
                                .as_deref()
                                .map(|s| s.display().to_string())
                                .unwrap_or("FFmpeg path not set".to_owned());
                        ui.label(filename).on_hover_text(&filepath);
                    });
                    ui.horizontal(|ui| {
                        if gui.state.path_export_dir.is_none() {
                            let export_dir_button = small_button(
                                ui,
                                Some(60.),
                                "Folder",
                                "Select where resulting files should be saved",
                                None
                            );
                            if export_dir_button.clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    gui.state.path_export_dir = Some(path.clone());
                                }
                            }
                        } else {
                            let clear_dir_button = small_button(ui, Some(60.), "Clear", "Clear export folder", None);
                            if clear_dir_button.clicked() {
                                gui.state.clear_export_dir();
                            }
                        }
                        let dirname = gui.state.path_export_dir
                                .as_deref()
                                .and_then(|path| filename_truncate(path, Some(12), Some("...")))
                                .unwrap_or("Select a folder".to_string());
                        let filepath = gui.state.path_export_dir
                                .as_deref()
                                .map(|s| s.display().to_string())
                                .unwrap_or("Select a folder".to_owned());
                        ui.label(dirname).on_hover_text(&filepath);
                    });
                });
                columns[2].vertical(|ui| {
                    ui.label(bold_font("Export geo-data", None))
                        .on_hover_text("Export geo-data with current settings to various formats");
                    ui.separator();
                    ui.horizontal(|ui| {
                        if gui.state.eaf_file.is_none() {
                            let load_eaf_button = small_button(
                                ui,
                                Some(60.),
                                "ELAN-file",
                                "Load an ELAN-file (.eaf). Select tier in Map view to filter geo-data.",
                                None
                            );
                            if load_eaf_button.clicked() {
                                if let Some(path) = rfd::FileDialog::new().add_filter("elan", ELAN_EXT).pick_file() {
                                    match Eaf::read(&path) {
                                        Ok(eaf) => {
                                            // gui.state.eaf_tier_names = eaf.tier_id_len();
                                            gui.state.eaf_tier_names = eaf_tier_id_len_list(&eaf);
                                            gui.state.eaf_file = Some(eaf);
                                            gui.state.path_eaf_active = Some(path.to_owned());
                                            gui.state.path_eaf_selected = Some(path.to_owned());
                                        },
                                        Err(err) => gui.set_error(&format!("Failed to read ELAN-file: {err}")),
                                    }
                                }
                            }
                        } else {
                            let clear_eaf_button = small_button(
                                ui,
                                Some(60.),
                                "Clear",
                                "Clear selected ELAN-file.",
                                None
                            );
                            if clear_eaf_button.clicked() {
                                gui.state.clear_eaf();
                            }
                        }
                        let filename = gui.state.path_eaf_active
                                .as_deref()
                                .and_then(|path| filename_truncate(path, Some(12), Some("...")))
                                .unwrap_or("No ELAN-file loaded".to_string());
                        let filepath = gui.state.path_eaf_active
                                .as_deref()
                                .map(|s| s.display().to_string())
                                .unwrap_or("No ELAN-file loaded".to_owned());
                        ui.label(filename).on_hover_text(&filepath);
                    });
                    ui.add_space(10.);
                    // ui.columns(2, |columns| {
                    //     columns[0].label("Geo shape:");
                    //     columns[1].label(gui.state.cache.map.geotype().to_string());
                    //     columns[0].label("Features").on_hover_text("Number of resulting points or lines with the selected tier and geo shape");
                    //     let feature_len = match gui.state.source().is_empty() {
                    //         true => 0,
                    //         false => gui.state.cache.map.len_features(),
                    //     };
                    //     columns[1].label(&format!("{}", feature_len));
                    // });
                    ui.horizontal(|ui| {
                        ui.label("Geo shape:");
                        ui.label(gui.state.cache.map.geotype().to_string());
                    });
                    ui.horizontal(|ui| {
                        ui.label("Features:").on_hover_text("Number of resulting points or lines with the selected tier and geo shape");
                        let feature_len = match gui.state.source().is_empty() {
                            true => 0,
                            false => gui.state.cache.map.len_features(),
                        };
                        ui.label(&format!("{}", feature_len));
                    });
                });

                // Export plot as CSV, current X/Y values
                columns[3].vertical(|ui| {
                    ui.label(bold_font("Export CSV", None))
                     .on_hover_text("Export CSV-file. Set value type in plot view.");
                    ui.separator();
                    ui.horizontal(|ui| {
                       ui.label("X-axis:");
                       ui.label(gui.state().cache.plot.x_axis_type.as_str());
                    });
                    ui.horizontal(|ui| {
                       ui.label("Y-axis:");
                       ui.label(gui.state().cache.plot.y_axis_type.as_str());
                    });
                });

                // Session summary
                columns[4].vertical(|ui| {
                    if gui.state.source().is_empty() {
                        ui.label(bold_font("Import source files for summary", None));
                        ui.separator();
                    } else {
                        let device = gui.state().cache.summary().device.to_string();
                        ui.label(bold_font(&device, None));
                        ui.separator();
                        ui.label(format!("{}x{}",
                            gui.state().cache.summary().resolution.0,
                            gui.state().cache.summary().resolution.1,
                        ));
                        ui.label(gui.state().cache.summary().creation_time.map(|dt| dt.to_string()).unwrap_or("Failed to determine creation time".to_owned()));
                        ui.label(format!("{} mins {} secs",
                            gui.state().cache.summary().duration.whole_minutes(),
                            gui.state().cache.summary().duration.subsec_milliseconds() / 1000
                        ));
                        ui.label(format!("{} points", gui.state().cache.summary().points));
                    }
                });
            });
            ui.columns(5, |columns| {
                // Export buttons aligned vertically

                // Import source
                columns[0].vertical(|ui| {
                    ui.separator();
                    ui.horizontal(|ui| {

                        ui.add_enabled_ui(gui.state.source_file_active.is_some(), |ui| {
                            let import_button = small_button(
                                ui,
                                Some(60.),
                                "Import",
                                "Locate files and import telemetry",
                                Some("Select a source file.")
                            );
                            if import_button.clicked(){
                                if gui.state.source_file.is_none() && gui.state.source_file_active.is_none() {
                                    gui.set_error("No file selected");
                                }
                                if gui.state.source_file.is_none() && gui.state.source_file_active.is_some() {
                                    gui.state.source_file = gui.state.source_file_active.to_owned();
                                }

                                if gui.state.source_dir.is_none() {
                                    match gui.state.source_dir_active.is_some() {
                                        true => gui.state.source_dir = gui.state.source_dir_active.to_owned(),
                                        false => {
                                            let parent_dir = gui.state.source_file.as_ref().and_then(|f| f.parent());
                                            gui.state.source_dir = parent_dir.map(|d| d.to_path_buf());
                                            gui.state.source_dir_active = parent_dir.map(|d| d.to_path_buf());
                                        },
                                    }
                                };
                                gui.source_load();
                            }
                        });
                        ui.add_enabled_ui(!gui.state.source.is_empty(), |ui| {
                            let reset_button = small_button(
                                ui,
                                Some(60.),
                                "Reset",
                                "Reset state.",
                                None
                            );
                            if reset_button.clicked() {
                                gui.reset(gui.context.to_owned());
                            }
                        });
                    });
                });

                // Join clips, export ELAN-file
                columns[1].vertical(|ui| {
                   ui.separator();
                   ui.add_enabled_ui(!gui.state.source.is_empty() && gui.state.path_export_dir.is_some(), |ui| {
                       let export_eaf_button = small_button(
                           ui,
                           Some(60.),
                           "Export",
                           "Join clips and generate an ELAN-file with linked media files and optional telemetry.",
                           Some("No source files imported or an export folder has not been selected.")
                       );
                       // let export_button = ui.small_button("Export")
                       //     .on_hover_text("Join clips and generate an ELAN-file with linked media files and optional telemetry.")
                       //     .on_disabled_hover_text("Import a source file.");
                       if export_eaf_button.clicked() {
                           gui.state.export_dialog_open = true;
                           gui.state.status_export = Export::ready(Some("Ready to export"));
                       };
                   });
                });

                // Export geo-data
                columns[2].vertical(|ui| {
                    ui.separator();
                    let export_geo_button = small_button(
                        ui,
                        Some(60.),
                        "Export",
                        "Export geo-data with current geo shape.",
                        Some("No source files imported.")
                    );
                    if export_geo_button.clicked() {
                        gui.state.status_export = Export::ready(Some("Select formats"));
                        gui.state.geo_export_open_dialog = true;
                    };
                });

                // Export plot data
                columns[3].vertical(|ui| {
                    ui.separator();
                    ui.add_enabled_ui(!gui.state.source.is_empty(), |ui| {

                        let export_csv_button = small_button(
                            ui,
                            Some(60.),
                            "Export",
                            "Export plot data as CSV-file",
                            Some("No source files imported.")
                        );
                        if export_csv_button.clicked() {
                            if gui.state.cache.plot.y_axis_type.is_none() {
                                gui.set_error("No plot data selected for Y-axis");
                            } else {
                                if let Some(dir) = rfd::FileDialog::new()
                                    .pick_folder() {
                                    match gui.state.source().export_file_name("csv") {
                                        Some(name) => {
                                            let path = dir.join(name);
                                            match gui.state.cache.plot.write_csv(&path) {
                                                Ok(p) => {
                                                    gui.state.plot_export_path = Some(p.to_owned());
                                                    let msg = format!("Exported {} data to {}",
                                                        gui.state.cache.plot.y_axis_type
                                                            .as_str()
                                                            .to_ascii_lowercase(),
                                                        p.display()
                                                    );
                                                    gui.set_notification(&msg);
                                                },
                                                Err(err) => {
                                                    let error = GeoElanError::map_context(
                                                        err,
                                                        &format!("Failed to export CSV to {}", path.display())
                                                    );
                                                    gui.set_error(&error.to_string());
                                                },
                                            }
                                        },
                                        None => {
                                            let error = GeoElanError::map_context(
                                                GeoElanError::DeriveFileNameError,
                                                "Failed to derive CSV path"
                                            );
                                            gui.set_error(&error.to_string());
                                        },
                                    }
                                };
                            }
                        }
                    });
                });

                // Details imported session
                columns[4].vertical(|ui| {
                    ui.separator();
                    ui.add_enabled_ui(!gui.state.source.is_empty(), |ui| {
                        let summary_button = small_button(
                            ui,
                            Some(60.),
                            "Details",
                            "Detailed information for the imported recording session.",
                            Some("No source files imported.")
                        );
                        if summary_button.clicked() {
                            gui.state.summary_dialog_open = true;
                        };
                    });
                });
            });
        });
}
