use std::fmt::format;

use egui::{Button, ComboBox, Rect, Ui, Vec2, cache};
use geoelan_lib::{DataType, Eaf, GeoElanError, GeoElanPlot, cam2eaf_single, eaf::{eaf_from_source, eaf_tier_id_len_list}, geo::{GeoType, SatelliteLockLevel}, support::ELAN_EXT};
use walkers::{Map, Style, lon_lat};
use walkers_extras::{GeoJsonLayer, Places};

use crate::gui::{Export, ExportStatus, GeoElanGui, GeoElanMap, state::GeoElanView};

pub fn generate_central_panel(gui: &mut GeoElanGui, ui: &mut Ui) {
    match gui.view() {
        &GeoElanView::Init => {
            egui::CentralPanel::default().show(ui, |ui| {
                if let Some(path) = gui.state.source_file.as_ref() {
                    ui.with_layout(
                        egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                            let filename = path
                                .file_name()
                                .unwrap_or_default();
                            let msg = format!("{} set.\nTo locate the remaining clips for that recording session, check 'Locate files'.\nClick 'Import' to extract telemetry.", filename.display());
                            let text = egui::RichText::new(msg)
                                .size(20.0)
                                .strong();
                            ui.label(text);
                        },
                    );
                } else {
                    ui.with_layout(
                        egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                            let link_devies = ui.link(egui::RichText::new("Select or drop an unedited video file from a supported device.\nClick here to list supported devices.")
                                .size(20.0)
                                .strong());
                            if link_devies.clicked() {
                                gui.state.view_info = crate::gui::state::GeoElanViewInfo::Devices;
                                gui.state.info_dialog_open = true;
                            }
                        },
                    );
                }
            });
        },

        &GeoElanView::Plot => {
            // Side panel, data type selection
            if &gui.state.cache.selected == &DataType::None {
                gui.state.cache.plot = GeoElanPlot::default();
            } else if &gui.state.cache.selected != &gui.state.cache.plot.y_axis_type
            || &gui.state.cache.selected_x_axis != &gui.state.cache.plot.x_axis_type {
                gui.state.plot_auto_bounds = true;
                gui.state.cache.plot = match GeoElanPlot::new(
                    &mut gui.state.source,
                    &gui.state.cache.selected_x_axis,
                    &gui.state.cache.selected,
                    Some(gui.state.downsample_selected_imu as usize),
                    true,
                ) {
                    Ok(plot) => plot,
                    Err(err) => {
                        gui.set_error(&format!("Error generating plot: {err}"));
                        GeoElanPlot::default()
                    },
                }
            }
            egui::Window::new("Plot")
                .title_bar(true)
                .collapsible(true)
                .resizable(false)
                .max_width(150.)
                .anchor(egui::Align2::RIGHT_TOP, [-20., 40.])
                .show(ui, |ui| {
                    ui.heading("Y-axis");
                    if gui.state.cache.selected.is_imu() && &gui.state.cache.selected_x_axis == &DataType::Distance {
                        gui.state.cache.selected_x_axis = DataType::Count;
                    }
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::None, "No data");
                    ui.label("IMU data").on_hover_text("Inertial Movement Unit data");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Accelerometer, "Accelerometer");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Gyroscope, "Gyroscope");
                    if gui.state.source().device().is_gopro() {
                        ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Gravity, "Gravity")
                            .on_hover_text("Direction of gravity in relation to the camera");
                    }
                    ui.label("Geo data");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Altitude, "Altitude");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Latitude, "Latitude");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Longitude, "Longitude");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Speed2d, "Speed (2D)");
                    ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::Speed3d, "Speed (3D)");
                    if gui.state.source().device().is_gopro() {
                        ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::SatelliteLockLevel, "Satellite lock level").on_hover_text("Preferrably 3 (3D lock)");
                        ui.radio_value(&mut gui.state.cache.selected, geoelan_lib::DataType::DilutionOfPrecision, "Dilution of precision").on_hover_text("Preferrably < 5");
                    }

                    ui.separator();

                    ui.heading("X-axis");
                    ui.radio_value(&mut gui.state.cache.selected_x_axis, geoelan_lib::DataType::Count, "Sample count")
                        .on_hover_text("Sample count");
                    ui.radio_value(&mut gui.state.cache.selected_x_axis, geoelan_lib::DataType::TimestampSeconds, "Timestamp (sec)")
                        .on_hover_text("Timestamp in seconds");
                    if !gui.state.cache.selected.is_imu() {
                        ui.radio_value(&mut gui.state.cache.selected_x_axis, geoelan_lib::DataType::Distance, "Distance (km)")
                            .on_hover_text("Distance in kilometers");
                    }
                });
            egui::CentralPanel::default()
                .show(ui, |ui| {
                    ui.input(|input| {
                        if input.key_pressed(egui::Key::Space) {
                            gui.state.plot_auto_bounds = true;
                        };
                    });
                    egui_plot::Plot::new("Plot")
                        .legend(egui_plot::Legend::default().position(egui_plot::Corner::LeftTop))
                        .show(ui, |plot_ui| {
                            plot_ui.line(
                                egui_plot::Line::new("x", egui_plot::PlotPoints::Borrowed(
                                    gui.state.cache.plot.plotpoints_x()
                                )).name("x")
                            );
                            plot_ui.line(
                                egui_plot::Line::new("y", egui_plot::PlotPoints::Borrowed(
                                    gui.state.cache.plot.plotpoints_y()
                                )).name("y")
                            );
                            plot_ui.line(
                                egui_plot::Line::new("z", egui_plot::PlotPoints::Borrowed(
                                    gui.state.cache.plot.plotpoints_z()
                                )).name("z")
                            );

                            if gui.state.plot_auto_bounds {
                                plot_ui.set_auto_bounds(egui::Vec2b::new(true, true));
                                gui.state.plot_auto_bounds = false;
                            }
                        })
                        .response
                });
        },
        &GeoElanView::Map => {
            // gui.state.cache.map.tiles = GeoElanMap::openstreetmap(gui.context.clone());
            // let map = gui.state.cache.map.map();
            // map = map.with_layer(&mut tiles, 0.);
            egui::CentralPanel::default()
                .show(ui, |ui| {
                    if gui.state.cache.map.reload_mapdata {
                        gui.state.cache.map.places();
                        // gui.state.cache.map.reload_mapdata = false;
                        gui.state.reload_map_reset();
                    };

                    let map = gui.state.cache.map.map();
                    ui.add(map);

                    // RIGHT TOP
                    egui::Window::new("Map")
                        .title_bar(true)
                        .collapsible(true)
                        .resizable(false)
                        .anchor(egui::Align2::RIGHT_TOP, [-20., 40.])
                        .show(ui.ctx(), |ui| {
                            ui.heading("Summary");
                            ui.columns(2, |columns| {
                                columns[0].label("Points");
                                columns[1].label(&format!("{}", gui.state.cache.map.len_points()));
                                columns[0].label("Features").on_hover_text("Number of resulting points or lines with the selected tier and geo shape");
                                columns[1].label(&format!("{}", gui.state.cache.map.len_features()));
                                columns[0].label("Geo shape");
                                columns[1].label(&format!("{}", gui.state.cache.map.geotype().to_string()));
                                columns[0].label("Distance (km)").on_disabled_hover_text("Distance travelled following the points.");
                                columns[1].label(&format!("{:.2}", gui.state.cache.map.geoshape.distance()));
                                columns[0].label("Displacement (km)").on_hover_text("Distance between first and last point.");
                                columns[1].label(&format!("{:.2}", gui.state.cache.map.geoshape.displacement())).on_hover_text("Represents summed distance for underlying point clusters for some geo shapes");
                                // columns[0].label("Downsample factor");
                                // columns[1].label(&format!("{}", gui.state.downsample_current_geo));

                                // columns[0].label("annot index active");
                                // columns[1].label(&format!("{:?}", gui.state.eaf_tier_filtered_index_active));
                                // columns[0].label("annot index selected");
                                // columns[1].label(&format!("{:?}", gui.state.eaf_tier_filtered_index_selected));
                                // columns[0].label("filtered tier len");
                                // columns[1].label(&format!("{:?}", gui.state.eaf_tier_filtered.as_ref().map(|t| t.len())));

                                if gui.state.source().device().is_gopro() {
                                    columns[0].label("Dilution of precision");
                                    columns[1].label(&format!("{}", gui.state.gps_dilution_of_precision_active));
                                    columns[0].label("Satellite lock level");
                                    columns[1].label(&format!("{}",
                                        SatelliteLockLevel::from_f64(
                                            gui.state.gps_satellite_lock_level_active as f64
                                        )
                                    ));
                                };
                            });


                            // gopro gps filter
                            if gui.state().source().device().is_gopro() {

                                ui.add_space(20.);
                                ui.separator();
                                ui.add_space(20.);

                                ui.heading("GoPro GPS filter").on_hover_text("GoPro cameras log dilution of precision and satellite lock level for each point.");
                                ui.columns(2, |columns| {
                                    let dop_min = gui.state.cache.map.dilution_of_precision_min;
                                    let dop_max = gui.state.cache.map.dilution_of_precision_max;
                                    if let (Some(min), Some(max)) = (dop_min.as_ref(), dop_max.as_ref()) {
                                        columns[0].label("Dilution of precision (max)").on_hover_text("Any point with an equal or lower value will be included.");
                                        let min = if min < &1. {
                                            0.
                                        } else {
                                            min - 1.
                                        };
                                        let slider_dop = egui::Slider::new(
                                            &mut gui.state.gps_dilution_of_precision_selected,
                                            // min ..= max.ceil(),
                                            min ..= *max,
                                        );
                                        columns[1].add(slider_dop)
                                            .on_hover_text("Only include points below this level. Ideally < 5.");
                                    }

                                    columns[0].label("Satellite lock level (min)").on_hover_text("Any point with an equal or higher value will be included.");
                                    columns[1].horizontal(|ui| {
                                        ui.radio_value(&mut gui.state.gps_satellite_lock_level_selected, 0, "None")
                                            .on_hover_text("Include points with no satellite lock");
                                        ui.radio_value(&mut gui.state.gps_satellite_lock_level_selected, 2, "2D lock")
                                            .on_hover_text("Include points with at least 2D satellite lock (latitude, longitude)");
                                        ui.radio_value(&mut gui.state.gps_satellite_lock_level_selected, 3, "3D lock")
                                            .on_hover_text("Include points with at least 3D satellite lock (latitude, longitude, altitude)");
                                    });
                                });

                                // if gui.state.gps_satellite_lock_level_selected != gui.state.gps_satellite_lock_level_active || gui.state.gps_dilution_of_precision_selected != gui.state.gps_dilution_of_precision_active {
                                if gui.state.reload_map_gopro() {
                                    // println!("lock -> {} | dop -> {}",
                                    //     gui.state.gps_satellite_lock_level_selected,
                                    //     gui.state.gps_dilution_of_precision_selected,
                                    // );
                                    gui.state.cache.map
                                        .with_lock_dop_mut(
                                            Some(gui.state.gps_satellite_lock_level_selected as u32),
                                            Some(gui.state.gps_dilution_of_precision_selected as f64),
                                            gui.state.eaf_tier.as_ref(),
                                            Some(gui.state.downsample_current_geo as usize)
                                        );
                                    // gui.state.gps_satellite_lock_level_active = gui.state.gps_satellite_lock_level_selected;
                                    // gui.state.gps_dilution_of_precision_active = gui.state.gps_dilution_of_precision_selected;
                                    // gui.state.cache.map.reload_mapdata = true;
                                }
                                if ui.button("Reset").on_hover_text("Set dilution of precision to its maximum and satellite lock level to its minimum values").clicked() {
                                    if let Some(max) = gui.state.cache.map.dilution_of_precision_max {
                                        gui.state.gps_dilution_of_precision_selected = max;
                                    }
                                    if let Some(min) = gui.state.cache.map.satellite_lock_level_min {
                                        gui.state.gps_satellite_lock_level_selected = min as u32;
                                    }
                                }
                            }

                            ui.add_space(20.);
                            ui.separator();
                            ui.add_space(20.);

                            ui.heading("ELAN");
                            // Select ELAN-file
                            ui.horizontal(|ui| {
                                let filename = gui.state.path_eaf_active
                                        .as_deref()
                                        .and_then(|s| s.file_name().map(|f| f.to_str().unwrap_or_default()))
                                        .unwrap_or("No ELAN-file loaded");
                                let filepath = gui.state.path_eaf_active
                                        .as_deref()
                                        .map(|s| s.display().to_string())
                                        .unwrap_or("No ELAN-file loaded".to_owned());
                                ui.label(filename).on_hover_text(&filepath);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                                    if gui.state.eaf_file.is_none() {
                                        if ui.small_button("ELAN-file").on_hover_text("Select an ELAN-file with annotations you wish to geo-reference. 'Geo-tiers' will be skipped.").clicked() {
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
                                        if ui.small_button("Clear").on_hover_text("Clear selected ELAN-file").clicked() {
                                            gui.state.clear_eaf();
                                        }
                                    }
                                });

                            });

                            // Select ELAN-tier
                            if gui.state.eaf_file.is_some() && gui.state.eaf_tier.is_none() {
                                ui.add_space(10.);
                                ui.label("Tiers:");
                                ui.add_space(10.);
                                if let Some(eaf) = gui.state.eaf_file.as_ref() {
                                    egui::ScrollArea::vertical().max_height(200.).show(ui, |ui| {
                                        for (tier_id, len) in gui.state.eaf_tier_names.iter() {
                                            ui.horizontal(|ui| {
                                                ui.label(&format!("{} ({} annotations)", tier_id, len));
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                                                    if ui.small_button("Select").on_hover_text("Select tier to apply its annotation values and filter geo-data on annotation timestamps").clicked() {
                                                        gui.state.eaf_tier = eaf
                                                            .get_tier(tier_id.as_str())
                                                            .map(|t| t.to_owned());
                                                    }
                                                });
                                            });
                                        }
                                    });
                                };
                                ui.add_space(20.);
                            }

                            // prioritise filtered tier (annotations showing), then full tier
                            let active_tier = gui.state.eaf_tier_filtered
                                .as_ref()
                                .or(gui.state.eaf_tier.as_ref())
                                .cloned();
                            if let Some(tier) = active_tier {
                                let selected_geotype = gui.state.cache.map.geotypes.selected.to_owned();
                                // only do this on change
                                // if gui.state.cache.map.geotypes.selected != gui.state.cache.map.geotypes.active {
                                if gui.state.reload_map_tier() {
                                    gui.state.cache.map.with_tier_mut(
                                        &tier,
                                        Some(&selected_geotype),
                                        None);
                                    gui.state.cache.map.geotypes.active = gui.state.cache.map.geotypes.selected.to_owned();
                                    gui.state.cache.map.reload_mapdata = true;
                                }

                                ui.label("Selected tier:");
                                let mut clear_tier = false;
                                ui.horizontal(|ui| {
                                    ui.label(format!("{} ({} annotations)", tier.tier_id.as_str(), tier.len()));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                                        if ui.small_button("Clear").clicked() {
                                            clear_tier = true;
                                        }
                                        let button_annotations = ui.small_button("Annotations").on_hover_text("List annotations and highlight corresponding points for selected annotation on map");
                                        if button_annotations.clicked() {
                                            gui.state.eaf_tier_filtered = gui.state.eaf_tier.clone();
                                            gui.state.geo_annotation_dialog_open = true;
                                        }
                                    });
                                });

                                if clear_tier {
                                    gui.state.clear_tier();
                                }

                                ui.add_space(20.);
                            };
                            ui.add_enabled_ui(gui.state.eaf_tier.is_some(), |ui| {
                                // Apply geo shape
                                ComboBox::from_label("Geo shape")
                                    .selected_text(gui.state().cache.map.geotypes.selected.to_string())
                                    .show_ui(ui, |ui| {
                                        for g in gui.state.cache.map.geotypes.available.keys() {
                                            ui.selectable_value(
                                                &mut gui.state.cache.map.geotypes.selected,
                                                GeoType::from_str(g),
                                                g
                                            );
                                        }
                                    });
                            });

                            // ui.add_space(10.);
                            // // geo export dialog
                            // ui.horizontal(|ui| {
                            //     let export_button = ui.button("Export geo-data")
                            //         .on_hover_text("Export geo-data with current settings to selected file formats.");
                            //     if export_button.clicked() {
                            //         gui.state.status_export = Export::ready(Some("Select formats"));
                            //         gui.state.geo_export_open_dialog = true;
                            //     };
                            // });
                        });
                });
        },
    }
}
