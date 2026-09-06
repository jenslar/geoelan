use egui::Ui;

use crate::{bold_font, gui::{GeoElanGui, state::GeoElanView}, sized_font};

pub fn generate_top_panel(gui: &mut GeoElanGui, ui: &mut Ui) {
    egui::Panel::top("top-panel").resizable(true)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(gui.state().cache.summary().points > 0, |ui| {
                    let text = bold_font("Map", Some(13.));
                    ui.selectable_value(&mut gui.state.view, GeoElanView::Map, text)
                        .on_hover_text("View map, settings for geo-referencing ELAN annoations. Only accessible if there is a GPS log.")
                });
                ui.add_enabled_ui(!gui.state().source().is_empty(), |ui| {
                    let text = bold_font("Plot", Some(13.));
                    ui.selectable_value(&mut gui.state.view, GeoElanView::Plot, text)
                        .on_hover_text("Plot telemetry");
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
                    if ui.button("Help").on_hover_text("Getting started and other help topics").clicked() {
                        gui.state.info_dialog_open = true;
                    }

                    //     ui,
                    //     Some(60.),
                    //     "Reset",
                    //     "Reset state.",
                    //     None
                    // );
                    // if reset_button.clicked() {
                    // if ui.button("Reset").on_hover_text("Clears all imports and resets state").clicked() {
                    //     gui.reset(gui.context.to_owned());
                    // }
                });
            });
        });
}
