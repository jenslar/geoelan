use std::path::PathBuf;

use egui::Ui;
use geoelan_lib::{Source, SourceDevice, time::{Duration, PlainDateTime}};

#[derive(Debug, Default)]
pub struct GeoElanSummary {
    // Vec<DATATYPE, COUNT>
    pub data_types: Vec<String>,
    pub video_paths: Vec<PathBuf>,
    pub resolution: (u16, u16),
    pub device: SourceDevice,
    pub creation_time: Option<PlainDateTime>,
    pub duration: Duration,
    pub points: usize,
}

impl GeoElanSummary {
    pub fn new(source: &Source, points: usize) -> GeoElanSummary {
        Self {
            data_types: source
                .data_types()
                .unwrap_or_default(),
            video_paths: source
                .paths()
                .iter()
                .map(PathBuf::from)
                .collect(),
            device: source.device.to_owned(),
            resolution: source.resolution,
            creation_time: Some(source.creation_time),
            duration: source.duration,
            points,
        }
    }

    pub fn show(&self, ui: &mut Ui) {
        ui.heading("Details");

        ui.add_space(20.);

            ui.columns(2, |columns| {
                columns[0].label("Model");
                columns[1].label(self.device.to_string());
                columns[0].label("Video resolution");
                columns[1].label(format!("{}x{}",
                    self.resolution.0,
                    self.resolution.1,
                ));
                columns[0].label("Creation time");
                columns[1].label(
                    self.creation_time
                        .map(|dt| dt.to_string())
                        .unwrap_or_default(),
                );
                columns[0].label("Duration");
                columns[1].label(format!("{} mins {} secs",
                    self.duration.whole_minutes(),
                    self.duration.subsec_milliseconds() / 1000
                ));
                columns[0].label("GPS");
                columns[1].label(format!("{} ({} points)",
                    if self.points > 0 {"Yes"} else {"No (disabled or unable to log points)"},
                    self.points
                ));
            });

            ui.add_space(20.);
            ui.separator();
            ui.add_space(20.);

            ui.heading("Telemetry, data types");

            ui.add_space(20.);
            ui.label("These are either the 'raw' data type names (GoPro) as they are stored wihtin the MP4-file or a descriptive data type name (insta360 X-series), depending on the device.");
            ui.add_space(20.);

            egui::ScrollArea::vertical().max_height(100.).show(ui, |ui| {
                for data_type in self.data_types.iter() {
                    ui.label(data_type);
                }
            });

            ui.add_space(20.);
            ui.separator();
            ui.add_space(20.);

            ui.heading("Located files for this recording session");

            ui.add_space(20.);
            ui.label("When importing video, the resolution of the selected clip will always be matched. I.e. if you wish to work with the high-resolution clips, ensure this is what you select as the initial source file.");
            ui.add_space(20.);

            for (i, path) in self.video_paths.iter().enumerate() {
                ui.label(&format!("{}. {}", i+1, path.file_name().unwrap_or(path.as_os_str()).display()))
                    .on_hover_text(path.display().to_string());
            }
    }
}
