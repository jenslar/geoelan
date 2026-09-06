use egui::Ui;

pub fn small_button(
    ui: &mut Ui,
    width: Option<f32>,
    button_text: &str,
    hover_text: &str,
    disabled_hover_text: Option<&str>,
) -> egui::Response {
    let button = ui.add_sized(
        [width.unwrap_or(50.), 15.],
        egui::Button::new(button_text)
    ).on_hover_text(hover_text);
    match disabled_hover_text {
        Some(text) => button.on_disabled_hover_text(text),
        None => button,
    }
}
