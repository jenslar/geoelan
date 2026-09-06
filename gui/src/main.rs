#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use egui::{FontData, FontDefinitions, FontFamily, FontId, RichText, TextStyle, Ui};
pub use geoelan_lib;

use crate::gui::GeoElanGui;
pub mod gui;

pub const MAIN_FONT_ID: &'static str = "main_font";
pub const MAIN_FONT_NAME: &'static str = "custom_main_font";
pub const BOLD_FONT_ID: &'static str = "bold_font";
pub const BOLD_FONT_NAME: &'static str = "custom_bold_font";

fn main() -> Result<(), eframe::Error> {
    // geoelan_lib::env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    // Set min width/height
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_min_inner_size([1024.0, 768.0]),
        ..Default::default()
    };

    // Set fonts
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(MAIN_FONT_ID.to_owned(),
       std::sync::Arc::new(
           FontData::from_static(include_bytes!("../assets/fonts/InterDisplay-Regular.ttf"))
       )
    );
    fonts.font_data.insert(BOLD_FONT_ID.to_owned(),
       std::sync::Arc::new(
           FontData::from_static(include_bytes!("../assets/fonts/InterDisplay-Bold.ttf"))
       )
    );
    fonts.families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, MAIN_FONT_ID.to_owned());
    fonts.families.insert(
        egui::FontFamily::Name(BOLD_FONT_NAME.into()),
        vec![BOLD_FONT_ID.to_owned()]
    );
    // fonts.families.get_mut(&FontFamily::Proportional).unwrap()
    //     .insert(1, "bold_font".to_owned());

    eframe::run_native(
        "GeoELAN",
        options,
        // Default::default(),
        Box::new(|cc| {
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(GeoElanGui::new(cc.egui_ctx.clone())))
        }),
    )
}

pub(crate) fn bold_font(text: &str, size: Option<f32>) -> RichText {
    let font_id = FontId::new(
        size.unwrap_or(12.),
        FontFamily::Name(BOLD_FONT_NAME.to_owned().into()),
    );
    RichText::new(text)
        .font(font_id)
}

pub(crate) fn bold_font_label(ui: &mut Ui, text: &str, size: Option<f32>) -> egui::Response {
    ui.label(bold_font(text, size))
}


pub(crate) fn sized_font(text: &str, size: f32) -> RichText {
    RichText::new(text).size(size)
}

pub(crate) fn sized_font_label(ui: &mut Ui, text: &str, size: f32) -> egui::Response {
    ui.label(sized_font(text, size))
}
