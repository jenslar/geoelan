use std::path::PathBuf;

use clap::Args;
use geoelan_lib::{GeoElanError, Scope, Source, SourceDevice, SourceMultiSession, init_logging_info_clean};
use log::info;

const ABOUT: &'static str = "Locate and group GoPro and insta360 video clips.

Either specify a clip to locate remaining clips in session for, or specify a camera vendor to locate all clips for, grouped by session.";

#[derive(Args, Debug, Clone)]
#[command(
    name = "locate",
    about = ABOUT,
    term_width = 80,
    // visible_alias = "l",
)]
pub struct Locate {
    // General

    #[arg(
        help = "Original GoPro/insta360 MP4-file. Clip to locate remaining clips in session for.",
        long = "source", short,
    )]
    pub source_path: Option<PathBuf>,

    #[arg(
        help = "Input directory for locating files.",
        short, long,
        required_unless_present = "source",
    )]
    indir: Option<PathBuf>,

    #[arg(
        help = "Camera vendor to locate files for.",
        short, long,
        value_parser = [
            "g", "gopro", // g = gopro
            "i", "insta", // i = insta360 (360 models only)
            // "v", "virb"   // v = virb
        ],
        requires = "indir"
    )]
    device: Option<String>,

    // VIRB options, temprarily removed

    // #[arg(
    //     help = "[VIRB] UUID for clip in session to locate.",
    //     short, long, conflicts_with = "video",
    // )]
    // fit_uuid: Option<String>,

    // #[arg(
    //     help = "[VIRB] FIT-file for selecting session.",
    //     short, long = "fit",
    //     conflicts_with_all = ["uuid", "video"],
    // )]
    // fit_path: Option<PathBuf>,
}

impl Locate {
    pub fn run(&self) -> Result<(), GeoElanError> {
        // match (self.verbose, self.quiet) {
        //     (true, false) => init_logging_debug(),
        //     // (false, false) => init_logging_info(),
        //     (false, false) => init_logging_info_clean(),
        //     (false, true) => (),
        //     _ => ()
        // }
        // match self.verbose {
        //     true => init_logging_debug(),
        //     false => init_logging_info_clean(),
        // }

        init_logging_info_clean();

        if let Some(s) = &self.source_path {
            let mut source = Source::new(s, self.indir.as_deref(), &Scope::Session)?;
            info!("\n┌─ Files ───");
            // info!("│ Located the following files:");
            for (i, path) in source.paths().iter().enumerate() {
                info!("│ {:2}. {}", i+1, path.display())
            }
            info!("├─ Summary ─");
            info!("│ Device:        {}", source.device().to_string());
            info!("│ Resolution:    {}x{}", source.width(), source.height());
            info!("│ Creation time: {}", source.creation_time.to_string());
            info!("│ Duration:      {}min {}s", source.duration.whole_minutes().to_string(), source.duration.subsec_milliseconds() as f64 / 1000.);
            info!("│ GPS:           {} points logged", source.geo(None, None).map(|g| g.len()).unwrap_or(0));
            info!("└───────────");
            return Ok(())
        }

        if let Some(dir) = &self.indir {
            let multisessions = SourceMultiSession::locate_all(dir, &self.device())?;
            info!("\nRecording sessions:\n");
            for (i1, multisession) in multisessions.iter().enumerate() {
                info!("┌─[ {:2 }] {} | {} | {}min {}s | GPS: {:?}",
                    i1 + 1,
                    multisession.device().map(|d| d.to_string()).unwrap_or("Unknown device".to_string()),
                    multisession.creation_time().map(|dt| dt.to_string()).unwrap_or_default(),
                    multisession.duration().whole_minutes().to_string(),
                    multisession.duration().subsec_milliseconds() as f64 / 1000.,
                    multisession.has_geo().unwrap_or(false),
                );
                if !multisession.paths_high_res().is_empty() {
                    info!("│ High-resolution clips ({}x{}):",
                        multisession.width_high().unwrap_or_default(),
                        multisession.height_high().unwrap_or_default()
                    );
                    for (i2, path) in multisession.paths_high_res().iter().enumerate() {
                        info!("│   {:2}. {}", i2+1, path.display())
                    }
                } else {
                    info!("│ High-resolution clips:\n│   None found");
                }
                if !multisession.paths_low_res().is_empty() {
                    info!("│ Low-resolution clips ({}x{}):",
                        multisession.width_low().unwrap_or_default(),
                        multisession.height_low().unwrap_or_default()
                    );
                    for (i3, path) in multisession.paths_low_res().iter().enumerate() {
                        info!("│   {:2}. {}", i3+1, path.display())
                    }
                } else {
                    info!("│ Low-resolution clips:\n│   None found");
                }
                info!("└──────");
            }
        }

        Ok(())
    }

    pub fn device(&self) -> SourceDevice {
        if let Some(path) = self.source_path.as_deref() {
            SourceDevice::from_path(path)
        } else if let Some(device) = self.device.as_deref() {
            match device {
                "g" | "gopro" => SourceDevice::GoProGeneric,
                "i" | "insta" => SourceDevice::Insta360Generic,
                _ => SourceDevice::Unknown
            }
        } else {
            SourceDevice::Unknown
        }
    }
}
