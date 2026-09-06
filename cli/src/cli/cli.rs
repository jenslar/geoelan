use clap::{Subcommand};
use geoelan_lib::GeoElanError;

use crate::cli::cam2geo::Cam2geo;

use super::{Cam2eaf, Eaf2geo, Inspect, Locate, Manual, Plot};

const NAME: &'static str = "geoelan";
const AUTHOR: &'static str = "Jens Larsson";
const ABOUT: &'static str = "GeoELAN is a command-line tool for annotating GoPro/insta360 GPS logs using ELAN. Locates and joins clips that belong to the same recording session. Inspects and plots telemetry. Generates ELAN file with geo-coordinates as an annotation tier and IMU as timeseries.

DEVICES:
- GPS + IMU:
  - GoPro Hero 5-11 Black, Hero 13 Black, Mission 1 series
  - insta360 X4, X5 with GPS remote
- IMU:
  - GoPro Hero 12 Black (no GPS module)
  - insta360 X4, X5 without GPS remote

IMPORTANT:
  Keep your original files (renaming is fine). Concatenating/converting video
  clips will discard telemetry, such as GPS-logs and identifiers.

REQUIREMENTS:
- FFmpeg:              https://ffmpeg.org (cam2eaf, for joining clips)
- ELAN:                https://archive.mpi.nl/tla/elan

HELP:
- Specific subcommand: geoelan help <subcommand>
- Example:             geoelan help eaf2geo

MANUAL:
- Print to screen:     geoelan manual
- Save as PDF:         geoelan manual --pdf

SOURCE:
- https://github.com/jenslar/geoelan
";
#[derive(clap::Parser, Debug)]
#[command(
    name = NAME,
    version,
    author = AUTHOR,
    about = ABOUT,
    term_width = 80,
)]
pub struct GeoElanCli {
    #[command(subcommand)]
    pub command: Option<GeoElanCommand>,
}

impl GeoElanCli {
    pub fn run(&self) -> Result<(), GeoElanError> {
        if let Some(cmd) = &self.command {
            return match cmd {
                GeoElanCommand::Cam2Eaf(cam2eaf) => cam2eaf.run(),
                GeoElanCommand::Cam2Geo(cam2geo) => cam2geo.run(),
                GeoElanCommand::Eaf2Geo(eaf2geo) => eaf2geo.run(),
                GeoElanCommand::Inspect(inspect) => inspect.run(),
                GeoElanCommand::Locate(locate) => locate.run(),
                GeoElanCommand::Manual(manual) => manual.run(),
                GeoElanCommand::Plot(plot) => plot.run(),
            }
        }

        // // run tui if no arg/cmd given
        // match tui::GeoelanTui::run() {
        //     Ok(_) => info!("Done."),
        //     Err(err) => error!("Exited TUI with error: {err}"),
        // }

        Ok(())
    }
}

#[derive(Subcommand, Debug)]
pub enum GeoElanCommand {
    #[command(
        // about = "Generate an ELAN-file from GoPro/VIRB footage.",
        about = "Generate an ELAN-file from GoPro and insta360 footage.",
        name = "cam2eaf",
        visible_alias = "c2e",
    )]
    Cam2Eaf(Cam2eaf),

    #[command(
        // about = "Generate an ELAN-file from GoPro/VIRB footage.",
        about = "Export and inspect geo-data.",
        name = "cam2geo",
        visible_alias = "c2g",
    )]
    Cam2Geo(Cam2geo),

    #[command(
        about = "Geo-reference ELAN-annotations.",
        name = "eaf2geo",
        visible_alias = "e2g",
    )]
    Eaf2Geo(Eaf2geo),

    #[command(
        // about = "Inspect GoPro GPMF, Garmin FIT data and MP4 files.",
        about = "Inspect GoPro, insta360 data and MP4 files.",
        visible_alias = "i",
    )]
    Inspect(Inspect),

    #[command(
        // about = "Locate GoPro and Garmin VIRB files.",
        about = "Locate GoPro and insta360 files.",
        visible_alias = "l",
    )]
    Locate(Locate),

    #[command(
        about = "View or save the manual as PDF.",
        visible_alias = "m",
    )]
    Manual(Manual),

    #[command(
        // about = "Plot GoPro or Garmin VIRB telemetry.",
        about = "Plot GoPro or insta360 telemetry.",
        visible_alias = "p",
    )]
    Plot(Plot),
}
